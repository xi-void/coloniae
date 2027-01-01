#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#![deny(unsafe_code, unsafe_op_in_unsafe_fn)]
mod audio;
use audio::Audio;
use coloniae::render::{Coverage, HostRequest};
mod construction;
mod files;
mod missions;
#[cfg(target_os = "linux")]
mod user_data;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;
use coloniae::render::{FileAction, FileMode, AUTO_SLOT};
use coloniae::sim::replay::save::Scenario;
use coloniae::{
    assets::Mission,
    logistics::campaign::{Order, ResultState},
};
use coloniae::{DISPLAY_NAME, SUBTITLE};
use files::{Files, ResultAction};
#[cfg(windows)]
use windows::{self as user_data, pointer};
mod display;
#[path = "display/pump.rs"]
mod pump;
use pump::pump_until;
#[cfg(target_os = "linux")]
mod pointer;
use display::Video;
mod startup;
use coloniae::assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers};
use coloniae::logistics::{
    schedule_delivery, schedule_economy, schedule_timber, GoldStart, Stock, ECONOMY_MAP,
};
use coloniae::render::{Camera, Interface, Renderer, Resolution};
use coloniae::roads::Edit;
use coloniae::sim::{
    replay::{Command, Replay},
    Pacer, TICK,
};
use coloniae::world::{Direction, Layer, Node, Queries, WorldRules};
use minifb::{InputCallback, Key};
use startup::{Exit, Launcher, Session};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::env;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

// A press and release can both arrive during one redraw. Capture the X11
// event order before the library reduces it to the final set of held keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Text(char),
    Game(Key),
    Diagnostic(Key),
    Campaign(Key),
    Files(FileMode),
    ReloadAudio,
    Fullscreen,
    ConfirmQuit,
    CloseFiles,
}

impl Press {
    fn resolve(self, paused: bool) -> Self {
        match self {
            Self::Game(Key::F1) if !paused => Self::Files(FileMode::Load),
            Self::Game(Key::F2) if !paused => Self::Files(FileMode::Save),
            other => other,
        }
    }
}

#[derive(Default)]
struct KeyEvents {
    held: Rc<RefCell<BTreeSet<Key>>>,
    presses: Rc<RefCell<Vec<Press>>>,
}

impl InputCallback for KeyEvents {
    fn add_char(&mut self, value: u32) {
        if let Some(c) = char::from_u32(value).filter(|c| !c.is_control()) {
            self.presses.borrow_mut().push(Press::Text(c));
        }
    }

    fn set_key_state(&mut self, key: Key, down: bool) {
        let mut held = self.held.borrow_mut();
        if !down {
            held.remove(&key);
        } else if held.insert(key) {
            let ctrl = held.contains(&Key::LeftCtrl) || held.contains(&Key::RightCtrl);
            let alt = held.contains(&Key::LeftAlt) || held.contains(&Key::RightAlt);
            #[cfg(windows)]
            let alt = alt || windows::alt();
            let shift = held.contains(&Key::LeftShift) || held.contains(&Key::RightShift);
            let event = match (key, ctrl) {
                (Key::F3 | Key::F4, false) if shift && !alt => Press::Diagnostic(key),
                (Key::F12, _) if shift => Press::ReloadAudio,
                (Key::C | Key::M | Key::B, false) if shift && !alt => Press::Diagnostic(key),
                (Key::F8 | Key::F9 | Key::F10 | Key::F11, _) if shift => Press::Campaign(key),
                (Key::Enter | Key::NumPadEnter, _) if alt => Press::Fullscreen,
                #[cfg(windows)]
                (Key::F4, _) if alt => Press::ConfirmQuit,
                (Key::Q, _) if alt => Press::ConfirmQuit,
                (Key::W, _) if alt => Press::CloseFiles,
                (Key::S, true) => Press::Files(FileMode::Save),
                (Key::O, true) => Press::Files(FileMode::Load),
                _ => Press::Game(key),
            };
            self.presses.borrow_mut().push(event);
        }
    }
}

#[test]
fn short_taps_keep_their_order_across_a_slow_redraw() {
    let mut keys = KeyEvents::default();
    for key in [Key::Key3, Key::Key3, Key::F, Key::Key5, Key::C] {
        keys.set_key_state(key, true);
        keys.set_key_state(key, true);
        keys.set_key_state(key, false);
    }
    assert_eq!(
        *keys.presses.borrow(),
        [Key::Key3, Key::Key3, Key::F, Key::Key5, Key::C].map(Press::Game)
    );
}

// A paused desktop cannot issue fresh orders. Keep the existing
// draft-cancel exception, which only takes effect on the next live tick.
fn accept_mouse_command(cmd: &Command, paused: bool) -> bool {
    !paused
        || matches!(
            cmd,
            Command::Build {
                edit: Edit::Cancel,
                ..
            }
        )
}

#[test]
fn paused_specialist_clicks_cannot_recruit_or_accumulate_on_resume() {
    let n = Node { x: 1, y: 1 };
    for order in [Order::Scout(n), Order::Survey(n)] {
        let cmd = Command::Campaign(order);
        assert_eq!(
            [true, true, true, false]
                .into_iter()
                .filter(|&pause| accept_mouse_command(&cmd, pause))
                .count(),
            1
        );
    }
    assert!(accept_mouse_command(
        &Command::Build {
            player: 0,
            edit: Edit::Cancel
        },
        true
    ));
}

fn pan_axes(held: impl Fn(Key) -> bool) -> (i32, i32) {
    (
        i32::from(held(Key::Right)) - i32::from(held(Key::Left)),
        i32::from(held(Key::Down)) - i32::from(held(Key::Up)),
    )
}

#[test]
fn arrows_pan_while_letters_keep_their_desktop_bindings() {
    let mut keys = KeyEvents::default();
    for key in [Key::W, Key::A, Key::S, Key::D, Key::C, Key::B, Key::M] {
        assert_eq!(pan_axes(|k| k == key), (0, 0));
        keys.set_key_state(key, true);
        keys.set_key_state(key, true);
        keys.set_key_state(key, false);
        assert_eq!(
            keys.presses.borrow_mut().drain(..).collect::<Vec<_>>(),
            [Press::Game(key)]
        );
    }
    assert_eq!(pan_axes(|k| matches!(k, Key::Up | Key::Right)), (1, -1));
    assert_eq!(pan_axes(|k| matches!(k, Key::Down | Key::Left)), (-1, 1));
    keys.set_key_state(Key::LeftShift, true);
    for key in [Key::C, Key::B, Key::M, Key::F3, Key::F4] {
        keys.set_key_state(key, true);
        assert_eq!(
            keys.presses.borrow_mut().pop(),
            Some(Press::Diagnostic(key))
        );
    }
}

fn play_key(
    key: Key,
    drafting: bool,
    paused: &mut bool,
    controls: &mut construction::Controls,
) -> bool {
    match key {
        Key::Escape if drafting => controls.cancel_draft(),
        Key::X if drafting && *paused => controls.cancel_draft(),
        Key::P => *paused = !*paused,
        _ => return false,
    }
    true
}

#[test]
fn cancelling_a_paused_draft_requires_explicit_resume() {
    let mut paused = false;
    let mut controls = construction::Controls::default();
    for key in [Key::P, Key::Escape] {
        assert!(play_key(key, true, &mut paused, &mut controls));
        assert!(paused, "unexpected resume on {key:?}");
    }
    assert!(controls.cancel_pending());
    assert!(play_key(Key::P, true, &mut paused, &mut controls));
    assert!(!paused);
    assert!(!play_key(Key::Escape, false, &mut paused, &mut controls));
}

fn main() -> std::process::ExitCode {
    #[cfg(windows)]
    windows::initialize();
    #[cfg(feature = "forest-wildlife")]
    eprintln!("coloniae: forest-wildlife v3 enabled");
    if let Err(e) = run() {
        eprintln!("coloniae: {e}");
        #[cfg(windows)]
        if env::args_os().len() == 1 {
            windows::message(&format!("Coloniae II could not start / Start fehlgeschlagen.\n{e}\nCheck your Gold installation and %LOCALAPPDATA%\\coloniae."));
        }
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

// Host pacing only. A replay has no notion of wall-clock speed.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Speed {
    #[default]
    Normal,
    Double,
    Quadruple,
    Eight,
    Fast,
}
impl Speed {
    fn toggle(&mut self, paused: bool) {
        if !paused {
            *self = match self {
                Self::Normal => Self::Double,
                Self::Double => Self::Quadruple,
                Self::Quadruple => Self::Eight,
                Self::Eight => Self::Fast,
                Self::Fast => Self::Normal,
            };
        }
    }
    fn factor(self) -> u32 {
        match self {
            Self::Normal => 1,
            Self::Double => 2,
            Self::Quadruple => 4,
            Self::Eight => 8,
            Self::Fast => 16,
        }
    }
}

// Limit time between input polls, never the number of earned simulation
// ticks. Each batch is bounded independently of the presentation rate.
#[cfg(test)]
fn pump(clock: &mut Pacer, mut step: impl FnMut()) {
    pump_until(clock, || {
        step();
        false
    })
}
#[derive(Default)]
struct Throughput {
    start: Option<(Instant, u64, Speed)>,
    warning: String,
}
impl Throughput {
    fn observe(
        &mut self,
        now: Instant,
        tick: u64,
        speed: Speed,
        paused: bool,
        debt: u128,
        fps: u32,
    ) {
        if paused
            || self
                .start
                .is_some_and(|(_, prev, s)| s != speed || tick < prev)
        {
            self.start = None;
            self.warning.clear();
        }
        if paused {
            return;
        }
        let (time, first, _) = *self.start.get_or_insert((now, tick, speed));
        let elapsed = now.duration_since(time);
        if elapsed >= Duration::from_secs(3) {
            let tps = (tick - first) as f64 / elapsed.as_secs_f64();
            let target = speed.factor() * 8;
            self.warning.clear();
            if debt > 0 || tps < 0.98 * f64::from(target) {
                self.warning = format!("  |  {tps:.1}/{target} ticks/s  debt={debt}");
                eprintln!("Playback{}", self.warning);
            }
            if env::var_os("S2_TIMING").is_some() {
                println!(
                    "rate={}x ticks={} seconds={:.4} ticks/s={tps:.2} debt={debt} fps={fps}",
                    speed.factor(),
                    tick - first,
                    elapsed.as_secs_f64()
                );
            }
            self.start = Some((now, tick, speed));
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let mut root = env::var_os("S2_DATA").map(PathBuf::from);
    let mut inspect = None;
    let mut load_path: Option<PathBuf> = None;
    let mut chapter = None;
    let mut silent = false;
    let mut display = display::Options::default();
    let mut inventory: Option<PathBuf> = None;
    let mut profile = coloniae::assets::VisualProfile::default();
    let mut roads = false;
    let mut hq = false;
    let mut demo = false;
    let mut timber = false;
    let mut economy = false;
    let mut viewer = false;
    let mut map_file: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--load") => {
                load_path = Some(
                    args.next()
                        .ok_or("--load requires a native save file")?
                        .into(),
                )
            }
            Some("--visual-profile") => {
                profile = args
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or("expected gold or cozy")?
                    .parse()?;
            }
            Some("--asset-coverage") => display.coverage = Coverage::All,
            Some("--asset-filter") => {
                display.coverage = args
                    .next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or("missing asset category")?
                    .parse()?
            }
            Some("--asset-inventory") => {
                inventory = Some(args.next().ok_or("expected an unused CSV path")?.into())
            }
            Some("--asset-report") => {
                display.asset_report =
                    Some(args.next().ok_or("expected an unused CSV path")?.into())
            }
            Some("--visual-pack") => {
                display.pack = Some(args.next().ok_or("expected a pack directory")?.into())
            }
            Some("--fullscreen") => display.fullscreen = Some(true),
            Some("--windowed") => display.fullscreen = Some(false),
            Some("--scaling") => {
                display.scaling = Some(
                    args.next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("missing scaling mode")?
                        .parse()?,
                )
            }
            Some("--resolution") => {
                display.resolution = Some(display::mode(
                    &args
                        .next()
                        .and_then(|v| v.into_string().ok())
                        .ok_or("missing resolution")?,
                )?)
            }
            Some("--silent") => silent = true,
            Some(opt @ ("--campaign" | "--world-campaign")) => {
                if chapter.is_some() {
                    return Err("select one campaign".into());
                }
                let world = opt == "--world-campaign";
                let value = args.next().ok_or("supply a chapter number or continue")?;
                let id = if value == "continue" {
                    None
                } else {
                    Some(value.to_str().ok_or("invalid chapter")?.parse()?)
                };
                chapter = Some((world, id));
            }
            Some("--viewer") => viewer = true,
            Some("--roads") => roads = true,
            Some("--delivery") => demo = true,
            Some("--timber") => timber = true,
            Some("--economy") => economy = true,
            Some("--hq" | "--play") => hq = true,
            Some("--data") => {
                root = Some(
                    args.next()
                        .ok_or("--data requires the installation directory")?
                        .into(),
                )
            }
            Some("--map") => {
                map_file = Some(args.next().ok_or("--map requires a WLD path")?.into())
            }
            Some("--inspect") => {
                let mut coordinate = || -> Result<i32, Box<dyn std::error::Error>> {
                    let v = args.next().ok_or("--inspect requires X and Y")?;
                    Ok(v.to_str().ok_or("invalid coordinate")?.parse()?)
                };
                inspect = Some(Node {
                    x: coordinate()?,
                    y: coordinate()?,
                });
            }
            Some("--version" | "-V") => {
                println!(
                    "coloniae {} ({DISPLAY_NAME} — {SUBTITLE})",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            Some("--help" | "-h") => {
                println!("{DISPLAY_NAME} — {SUBTITLE}\n\ncoloniae [--visual-profile gold|cozy] [--visual-pack DIR] [--asset-coverage | --asset-filter CATEGORY] [--asset-inventory CSV | --asset-report CSV] [--data DIR] [--map FILE] [--viewer | --inspect X Y | --roads | --load FILE | --play | --hq | --delivery | --timber | --economy]\n\
                With no mode, open the selected launcher (Gold by default). --viewer or a map alone opens the terrain viewer.\n\
                --fullscreen / --windowed, Alt+Enter to toggle. --scaling sharp|integer|stretch.\n\
                --resolution 640x480|800x600|1024x768|854x480|960x540|1280x720|1920x1080 sets the game framebuffer.\n\
                --version prints the engine version. DIR overrides S2_DATA and automatic Gold discovery.\n\
                Relative --map paths start in DIR. Relative --load paths to .s2rs saves start in the working directory.\n\
                --campaign 1..10 or --world-campaign 1..9 starts a Gold chapter. Use continue for latest unlocked. --silent disables audio. Wheel or Page Up/Down zooms, 0 resets. F12 opens options. F8 keys, F9 README, F10 CD, F11 MIDI. Shift+F12 reloads audio. Alt+Q confirms return to menu.\n\
                Enter closes diary. Point at a flag for F5 geologist, enemy post for F7 attack, shipyard for Shift+F8 ships, harbor for Shift+F9 expedition, destination for Shift+F10 sail, Shift+F11 found after landfall.\n\
                --asset-inventory writes known resources across texture sets and exits. --asset-report records encounters in the first session and enables coverage. Both need a new CSV path.\n\
                --inspect prints a wrapped node and local site checks without opening a window.\n\
                --roads assigns unclaimed land to player 0 in memory for construction tests.\n\
                --timber opens the MISS200 timber chain. Enter starts, Space pauses, Tab toggles 16x playback.\n\
                In --timber, C starts a woodcutter and M a sawmill on the selected site.\n\
                --delivery opens the MISS200 demo. Enter starts, Space pauses or resumes.\n\
                --economy starts AKARTE07 or OMAP07 with a planned road network and twelve workplaces. Tab toggles 16x.\n\
                Use L or the globe for the Landkarte. Click the map to center the view.\n\
                Use M or the second panel button for the main menu. Distribution (F4) is at top left and tools at top right.\n\
                --play or --hq starts a Roman HQ. Left-click terrain, buildings, flags and roads.\n\
                Right-click closes windows. Right drag pans. Space toggles Bauhilfe. P pauses. V cycles 1x/2x/4x/8x/16x. F2 saves and F1 loads while running. Ctrl+S and Ctrl+O also work while paused.\n\
                Click a row to save or load immediately, or select 1-9 or 0 and press Enter. Load row 11 is for autosaves. Escape closes a menu or cancels a draft before exit.\n\
                Cancelling while paused queues the cancellation until you resume. In play with F3 enabled, Shift+C/M start a woodcutter/sawmill and Shift+B requests a board.\n\
                F place/finish, R land, F6 water, 1..6 move/extend E SE SW W NW NE.\n\
                Backspace undo, X cancel, Delete remove, T walk or G ware between two flags.\n\
                Pan with arrow keys (left drag outside --play/--hq). Home returns to the start. In play, C toggles names, S toggles building status, H goes to HQ, B goes back. F3 toggles diagnostics. Shift+F3 toggles asset coverage. Shift+F4 cycles coverage filters. Escape exits.");
                return Ok(());
            }
            _ => {
                return Err(
                    format!("unknown argument {} (try --help)", arg.to_string_lossy()).into(),
                )
            }
        }
    }
    #[cfg(target_os = "linux")]
    let root = root
        .or_else(|| {
            let games = PathBuf::from(env::var_os("HOME")?).join("Games");
            ["siedler2", "settlers2"]
                .map(|name| games.join(name))
                .into_iter()
                .find(|dir| dir.join("S2.EXE").is_file())
        })
        .ok_or("Gold 1.51 not found. Use --data DIR with the German Gold or English GOG folder containing S2.EXE, DATA and GFX.")?;
    let modes = [
        viewer,
        roads,
        hq,
        demo,
        timber,
        economy,
        inspect.is_some(),
        load_path.is_some(),
        chapter.is_some(),
    ]
    .into_iter()
    .filter(|x| *x)
    .count();
    if modes > 1 {
        return Err(
            "select one of --viewer, --campaign, --world-campaign, --load, --inspect, --roads, --play/--hq, --economy, --timber or --delivery"
                .into(),
        );
    }
    if chapter.is_some() && map_file.is_some() {
        return Err("campaign chooses its own map".into());
    }
    if inventory.is_some()
        && (modes > 0
            || map_file.is_some()
            || display.asset_report.is_some()
            || display.coverage != Coverage::Off)
    {
        return Err("--asset-inventory runs alone without a map, session, filter or report".into());
    }
    if inspect.is_some() && (display.asset_report.is_some() || display.coverage != Coverage::Off) {
        return Err("--inspect does not render a session for asset coverage".into());
    }
    // Even an explicit pack path or a direct "continue" can depend on
    // migrated files. Help and standalone asset inventories stay read-only.
    #[cfg(windows)]
    let Some(root) = windows::installation::resolve(
        root,
        modes == 0 && inventory.is_none() && map_file.is_none(),
    )?
    else {
        return Ok(());
    };
    if inventory.is_none() {
        #[cfg(target_os = "linux")]
        user_data::migrate(&root)?;
        #[cfg(windows)]
        if inspect.is_none() {
            windows::start_log(&root)?;
        }
    }
    display.select(profile)?;
    if let Some(path) = inventory {
        let mut csv = Vec::new();
        Renderer::inventory(&root, &display.visuals, &mut csv)?;
        return Ok(std::io::Write::write_all(
            &mut std::fs::File::create_new(path)?,
            &csv,
        )?);
    }
    if display.asset_report.is_some() && display.coverage == Coverage::Off {
        display.coverage = Coverage::All;
    }
    let chapter = match chapter {
        Some((world, None)) => Some((world, missions::latest(world)?)),
        Some((world, Some(id))) => Some((world, id)),
        None => None,
    };
    if modes == 0 && map_file.is_none() {
        let mut audio = Audio::new(&root, silent);
        let mut video = Video::new(audio.display(), display);
        return startup::run(root, &mut audio, &mut video);
    }
    let options = Session {
        inspect,
        load_path,
        chapter,
        roads,
        hq,
        demo,
        timber,
        economy,
        map_file,
        stock: None,
        free: None,
        native: None,
    };
    let mut audio = Audio::new(
        &root,
        silent
            || !(options.chapter.is_some()
                || options.hq
                || options.load_path.is_some()
                || options.economy),
    );
    audio.follow_profile(profile);
    let mut video = Video::new(audio.display(), display);
    if matches!(
        session(&root, options, None, &mut audio, &mut video)?,
        Exit::Menu
    ) {
        startup::run(root, &mut audio, &mut video)?;
    }
    Ok(())
}

fn home_camera(replay: &Replay, size: Resolution, start: Node) -> Camera {
    let at = replay.logistics().map_or(start, |l| {
        l.depots()
            .next()
            .and_then(|d| replay.network().flag(d.flag))
            .map_or(l.depot().position, |j| j.position)
    });
    Camera::at(replay.world(), at).with_resolution(size)
}

fn economy_path(root: &std::path::Path) -> &'static str {
    if root.join(ECONOMY_MAP).is_file() {
        ECONOMY_MAP
    } else {
        "DATA/MAPS3/OMAP07.WLD"
    }
}

fn session(
    root: &std::path::Path,
    options: Session,
    mut launcher: Option<&mut Launcher>,
    audio: &mut Audio,
    video: &mut Video,
) -> Result<Exit, Box<dyn std::error::Error>> {
    let Session {
        inspect,
        load_path,
        mut chapter,
        native,
        roads,
        mut hq,
        demo,
        timber,
        mut economy,
        mut map_file,
        stock,
        free,
    } = options;
    let mut speed = Speed::Normal;
    let loaded = if let Some(source) = load_path.as_deref() {
        let (save, map) = files::startup(source, root, map_file)?;
        if let Some(host) = launcher.as_ref() {
            host.check_snapshot(&save)?;
        }
        map_file = Some(map);
        hq = true;
        chapter = save.mission();
        economy = save.scenario() == Scenario::Economy;
        Some(save)
    } else {
        None
    };
    let spec = match &loaded {
        Some(snapshot) => snapshot.mission_base(root)?,
        None if native.is_some() => {
            let key = native.unwrap();
            let mission = key.load(root)?;
            map_file = Some(key.map_path(&mission.path())?);
            Some(mission)
        }
        None if free.is_some() => {
            let path = map_file
                .as_deref()
                .and_then(std::path::Path::to_str)
                .ok_or("missing free game map")?;
            Some(free.unwrap().mission(root, path)?)
        }
        None => startup::mission(root, chapter)?,
    };
    if let Some(s) = &spec {
        hq = true;
        map_file.get_or_insert_with(|| s.path().into());
    }
    let economy_map = economy_path(root);
    let map_file = map_file.unwrap_or_else(|| {
        PathBuf::from(if economy {
            economy_map
        } else {
            "DATA/MAPS/MISS200.WLD"
        })
    });
    if (demo || timber) && !map_file.ends_with("DATA/MAPS/MISS200.WLD") {
        return Err("Both demos use the default MISS200 map. Use --hq for other maps.".into());
    }
    if economy && loaded.is_none() {
        if !map_file.ends_with(economy_map) {
            return Err(
                format!("--economy requires {economy_map}. Use --play for other maps.").into(),
            );
        }
        hq = true;
    }
    let interactive = hq;
    hq |= demo || timber;
    let path = root.join(map_file);
    let mut files = Files::new(root, &path, interactive);
    let mut map = Map::load(&path)?;
    if let Some(host) = launcher.as_deref_mut() {
        host.loading(video, root, &path, map.set, chapter)?;
    }
    if roads {
        map.world = map.world.with_fixture_owner(0).unwrap();
    }
    let mut sprites = if roads || hq {
        Some(FlagSprites::load(root, map.set)?)
    } else {
        None
    };
    let world = &map.world;
    if let Some(node) = inspect {
        let rules = WorldRules::load(root)?;
        inspect_node(&path, world, &rules, node);
        return Ok(Exit::Quit);
    }
    let visuals = video.overrides.visuals.clone();
    let mut gfx = Graphics::load(root, map.set)?.with_visuals(&visuals);
    let start = map.start.unwrap_or(Node {
        x: world.width() / 2,
        y: world.height() / 2,
    });
    let mut replay = if hq {
        startup::settlement(root, &mut map, gfx.rules(), spec, stock)?
    } else {
        Replay::new(Queries::new(&map.world, gfx.rules()), 1234)
    };
    replay.initialize_reserve();
    let mut world = replay.world();
    let mut workers = if hq {
        Some(Workers::load(root, &gfx, sprites.as_ref().unwrap())?)
    } else {
        None
    };
    let size = Resolution::ALL[video.mode];
    let mut desktop = if interactive {
        Some(Interface::with_resolution(
            InterfaceArt::for_player(root, &gfx, audio.language(), replay.campaign())?,
            size,
        ))
    } else {
        None
    };
    let mut paused = demo || timber;
    if timber {
        schedule_timber(&mut replay)?;
    }
    if demo {
        schedule_delivery(&mut replay)?;
    }
    if let Some(snapshot) = loaded {
        files.restore_interval(load_path.as_deref().unwrap(), &snapshot);
        replay = snapshot.resume(&replay)?;
        println!(
            "Loaded {} tick={}",
            path.display(),
            replay.simulation().ticks()
        );
    } else if economy {
        schedule_economy(&mut replay)?;
        // Apply the planned layout before host input can share the first tick.
        for edit in replay.step() {
            use coloniae::sim::replay::Outcome;
            if !matches!(
                edit.outcome,
                Outcome::Build(Ok(_)) | Outcome::Found(Ok(_)) | Outcome::Adjusted(Some(_))
            ) {
                return Err(format!("invalid settlement plan: {edit:?}").into());
            }
        }
    }
    let mut home = home_camera(&replay, size, start);
    let mut camera = home.with_zoom(audio.display().camera_zoom);
    let mut wheel = display::Wheel::default();
    let mut scene = Renderer::with_resolution(world, &gfx, size);
    let mut name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut replacement;
    let mut title = format!(
        "{DISPLAY_NAME}  |  {SUBTITLE}  |  Native  |  {name}  |  {} x {}",
        world.width(),
        world.height()
    );
    if let Some(host) = launcher {
        host.leave(video)?;
    }
    let mut filter = video.overrides.coverage;
    let mut report = video
        .overrides
        .asset_report
        .take()
        .map(std::fs::File::create_new)
        .transpose()?
        .map(std::io::BufWriter::new);
    let screen = video.open(&title, size, !interactive)?;
    let mut pointer = if interactive {
        pointer::Pointer::connect(&screen.window, screen.viewport())
    } else {
        None
    };
    let mut controls = construction::Controls::default();
    let mut last_status = String::new();
    if roads {
        screen.window.set_title(&format!(
            "{title}  |  Roads fixture  |  F flag, R land, F6 water, 1-6 direction"
        ));
    }
    let mut pacer = Pacer::default();
    let mut block_pointer = false;
    let mut pointer_cancelled = false;
    let mut notice = None;
    let mut throughput = Throughput::default();
    let mut overlay = !interactive;
    let mut last_mouse = None;
    let mut pan_fraction = 0u128;
    let mut recorded = false;
    if let Some(ui) = &mut desktop {
        ui.set_audio(audio.controls());
        ui.set_ui_scale(audio.display().ui_scale);
    }
    let mut save_report = |scene: &Renderer<'_>| -> std::io::Result<()> {
        if let Some(mut out) = report.take() {
            scene.write_coverage(&mut out)?;
            std::io::Write::flush(&mut out)?;
        }
        Ok(())
    };
    if filter != Coverage::Off {
        scene.set_coverage(filter, sprites.as_ref(), workers.as_ref(), desktop.as_ref());
    }
    audio.reset(&replay, load_path.is_some());
    let mut started = Instant::now();
    let mut last = started;
    let mut ambient = Duration::ZERO;
    let mut fps_start = started;
    let (mut frames, mut fps) = (0u32, 0u32);
    let mut dismiss_pending = false;
    'display: while screen.begin_frame() {
        let diary = replay.campaign().is_some_and(|c| c.diary().is_some());
        let lost = replay.campaign().is_some_and(|c| c.halted());
        let now = Instant::now();
        let elapsed = now - last;
        last = now;
        // Gold SAVEWIN takes input without stopping TRANS. Only P freezes time.
        if !paused && !lost && (!diary || dismiss_pending) {
            pacer.accrue(elapsed.saturating_mul(speed.factor()));
        }
        let mut file_action = None;
        for press in screen.take_presses() {
            if let Some(ui) = desktop
                .as_mut()
                .filter(|ui| ui.naming() && ui.files.is_none() && !diary)
            {
                let (key, ch) = match press {
                    Press::Text(c) => (None, Some(c)),
                    Press::Game(k) => (Some(k), None),
                    _ => continue,
                };
                if let Some(cmd) = ui.name_input(key, ch).filter(|_| !paused && !lost) {
                    controls.mouse(cmd, &replay);
                }
                continue;
            }
            let campaign_key = matches!(press, Press::Campaign(_));
            let press = press.resolve(paused);
            // File and campaign dialogs own input. A confirmation may be
            // dismissed, but keys must not open another panel over it.
            if let Some(ui) = desktop.as_mut().filter(|ui| ui.files.is_none()) {
                if ui.show_winner(&replay) && !matches!(press, Press::Fullscreen) {
                    if matches!(
                        press,
                        Press::Game(Key::Enter | Key::NumPadEnter | Key::Escape)
                            | Press::CloseFiles
                    ) {
                        ui.close_winner();
                        block_pointer = true;
                    }
                    continue;
                }
                if diary && matches!(press, Press::CloseFiles) {
                    dismiss_pending = true;
                    continue;
                }
                if (diary || ui.confirmation_open()) && matches!(press, Press::Files(_)) {
                    continue;
                }
                if !diary && ui.confirmation_open() {
                    match press {
                        Press::Game(Key::Enter | Key::NumPadEnter) => {
                            ui.option_key(Key::Enter);
                            continue;
                        }
                        Press::Game(Key::Escape | Key::P)
                        | Press::CloseFiles
                        | Press::Fullscreen => {}
                        _ => continue,
                    }
                }
            }
            let key = match press {
                Press::Diagnostic(key @ (Key::F3 | Key::F4)) => {
                    if key == Key::F4 && filter != Coverage::Off {
                        filter = scene.cycle_coverage_filter();
                        continue;
                    }
                    if filter == Coverage::Off {
                        filter = Coverage::All;
                    } else {
                        filter = Coverage::Off;
                    }
                    scene.set_coverage(
                        filter,
                        sprites.as_ref(),
                        workers.as_ref(),
                        desktop.as_ref(),
                    );
                    continue;
                }
                Press::Text(_) => continue,
                Press::Files(mode) => {
                    if let Some(ui) = &mut desktop {
                        if ui.files.as_ref().is_none_or(|dialog| dialog.mode != mode) {
                            file_action = None;
                            notice = None;
                            ui.open_files(files.open(mode));
                        }
                    }
                    continue;
                }
                Press::Fullscreen => {
                    screen.toggle(audio)?;
                    continue;
                }
                Press::ConfirmQuit => {
                    if let Some(ui) = desktop.as_mut().filter(|ui| !diary && ui.files.is_none()) {
                        ui.confirm_quit();
                    }
                    continue;
                }
                Press::ReloadAudio => {
                    audio.reload();
                    if let Some(ui) = &mut desktop {
                        ui.set_audio(audio.controls());
                    }
                    continue;
                }
                Press::CloseFiles => {
                    if desktop.as_ref().is_some_and(|ui| ui.files.is_some()) {
                        file_action = Some(FileAction::Cancel);
                    } else if let Some(ui) = &mut desktop {
                        ui.dismiss();
                    }
                    continue;
                }
                Press::Diagnostic(key)
                    if interactive
                        && overlay
                        && !diary
                        && !paused
                        && !lost
                        && desktop.as_ref().is_some_and(|ui| ui.files.is_none()) =>
                {
                    controls.input(key);
                    continue;
                }
                Press::Game(key) | Press::Campaign(key) | Press::Diagnostic(key) => key,
            };
            if let Some(dialog) = desktop.as_mut().and_then(|ui| ui.files.as_mut()) {
                if file_action.is_none() {
                    if key == Key::P {
                        paused = !paused;
                    } else {
                        file_action = files::key_action(key, dialog);
                    }
                }
                continue;
            }
            if !diary {
                if let Some(command) = desktop
                    .as_mut()
                    .and_then(|ui| ui.post_key(key, paused, &replay, &mut camera))
                {
                    if let Some(cmd) = command {
                        controls.mouse(cmd, &replay);
                    }
                    continue;
                }
            }
            match key {
                Key::Enter | Key::NumPadEnter | Key::Escape if diary => dismiss_pending = true,
                _ if diary && key != Key::P => {}
                _ if !campaign_key && desktop.as_mut().is_some_and(|ui| ui.option_key(key)) => {}
                _ if desktop
                    .as_mut()
                    .is_some_and(|ui| ui.map_key(key, paused, &replay, &mut camera)) => {}
                Key::F5 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11
                    if replay.campaign().is_some() && !paused && !lost =>
                {
                    if let Some(pos) = screen.mouse() {
                        let n = camera.pick(world, replay.network(), pos);
                        let order = match key {
                            Key::F5 => Order::Survey(n),
                            // Keep the legacy Attack tag readable, but new keyboard
                            // and mouse sorties both require current sight.
                            Key::F7 => Order::Sortie(n, 1, true),
                            Key::F8 => Order::Ships(n),
                            Key::F9 => Order::Expedition(n),
                            Key::F11 => Order::Found,
                            _ => Order::Sail(n),
                        };
                        controls.mouse(Command::Campaign(order), &replay);
                    }
                }
                Key::Escape if desktop.as_mut().is_some_and(Interface::dismiss) => {}
                _ if interactive
                    && play_key(
                        key,
                        replay.network().draft().is_some(),
                        &mut paused,
                        &mut controls,
                    ) => {}
                Key::Escape => break 'display,
                Key::Space if interactive => desktop.as_mut().unwrap().toggle_aid(),
                Key::V => speed.toggle(paused),
                Key::Tab if hq => {
                    speed = if speed == Speed::Fast {
                        Speed::Normal
                    } else {
                        Speed::Fast
                    }
                }
                Key::Space if hq => paused = !paused,
                Key::Enter if hq => paused = false,
                Key::Home => camera = home.with_zoom(camera.zoom()),
                Key::PageUp | Key::PageDown | Key::Key0 => {
                    let zoom = if key == Key::Key0 {
                        Default::default()
                    } else {
                        camera.zoom().step(key == Key::PageUp)
                    };
                    camera = camera.with_zoom(zoom);
                    audio.set_camera_zoom(zoom);
                }
                Key::F3 => overlay = !overlay,
                Key::F4 if interactive => desktop.as_mut().unwrap().toggle_priorities(),
                Key::M if interactive => desktop.as_mut().unwrap().toggle_main(),
                _ if roads
                    || (hq
                        && !paused
                        && (!demo || replay.simulation().ticks() >= 15)
                        && (!timber || replay.simulation().ticks() >= 21)) =>
                {
                    controls.input(key)
                }
                _ => {}
            }
        }
        let modal = desktop.as_ref().is_some_and(|ui| ui.files.is_some());
        // Accrue at the previous rate before reading input. A pause keeps
        // all debt, including steps already due at this input boundary.
        if !paused && !lost && (!diary || dismiss_pending) {
            pump_until(&mut pacer, || {
                if dismiss_pending {
                    let stamp = coloniae::sim::replay::Stamp {
                        tick: replay.simulation().ticks() + 1,
                        sequence: u32::MAX,
                    };
                    if !replay.scheduled(stamp) {
                        replay
                            .schedule(stamp, Command::Campaign(Order::Continue))
                            .expect("vacant diary slot");
                        dismiss_pending = false;
                    }
                }
                if let Some(message) = controls.tick(&mut replay, world, &mut camera) {
                    let (flags, segments) = replay.network().counts();
                    let status = format!("Flags {flags}  |  Roads {segments}  |  {message}");
                    if overlay {
                        screen.window.set_title(&format!("{title}  |  {status}"));
                    }
                    println!("{status}");
                }
                audio.campaign(&replay);
                match files.after_tick(&mut replay, economy) {
                    Ok(true) => {
                        files.capture(
                            &replay,
                            camera,
                            size,
                            &gfx,
                            (sprites.as_ref().unwrap(), workers.as_ref().unwrap()),
                            ((now - started).as_millis() / 150) as usize,
                        );
                        if let Some(d) = desktop.as_mut().and_then(|ui| ui.files.as_mut()) {
                            d.entries[AUTO_SLOT] = files.entry(AUTO_SLOT);
                        }
                    }
                    Ok(false) => {}
                    Err(error) => {
                        eprintln!("Autosave failed: {error}");
                        notice = Some((now, "host.autosave_failed"));
                    }
                }
                // As with a mailbox click, only a stamped input reaches
                // the simulation. Keep the player and diary slots free.
                if interactive {
                    let tick = replay.simulation().ticks();
                    if let Some(order) = files.reminder(tick) {
                        let stamp = coloniae::sim::replay::Stamp {
                            tick: tick + 1,
                            sequence: u32::MAX - 1,
                        };
                        if !replay.scheduled(stamp) {
                            replay
                                .schedule(stamp, Command::Manage(order))
                                .expect("vacant reminder slot");
                        }
                    }
                }
                replay
                    .campaign()
                    .is_some_and(|c| c.diary().is_some() || c.halted())
            });
        }
        let diary = replay.campaign().is_some_and(|c| c.diary().is_some());
        if let Some(c) = replay
            .campaign()
            .filter(|c| !recorded && !c.is_free() && c.result() == ResultState::Victory)
        {
            match missions::record(c, root) {
                Ok(()) if c.native_key().is_some() => (),
                Ok(()) => println!(
                    "Victory! Unlocked mask {:x}. Use {} continue.",
                    c.unlocked(),
                    if c.world_mode() {
                        "--world-campaign"
                    } else {
                        "--campaign"
                    }
                ),
                Err(e) => {
                    eprintln!("Campaign progress: {e}");
                    notice = Some((now, "host.progress_failed"))
                }
            }
            recorded = true;
        }
        throughput.observe(
            now,
            replay.simulation().ticks(),
            speed,
            paused || diary || lost,
            pacer.due(),
            fps,
        );
        let can_pan = !modal
            && !desktop.as_ref().is_some_and(|ui| {
                ui.document_open() || ui.confirmation_open() || ui.show_winner(&replay)
            })
            && !diary
            && !screen.key_down(Key::LeftCtrl)
            && !screen.key_down(Key::RightCtrl);
        let (horizontal, vertical) = pan_axes(|key| can_pan && screen.key_down(key));
        // Only camera input is limited after a long window stall.
        pan_fraction += elapsed.min(Duration::from_millis(100)).as_nanos() * 420;
        let distance = (pan_fraction / 1_000_000_000) as i32;
        pan_fraction %= 1_000_000_000;
        camera.pan_screen(world, horizontal * distance, vertical * distance);
        if let Some(ui) = &mut desktop {
            ui.fit_ui(diary);
            ui.set_rate(speed.factor());
            ui.set_paused(paused);
            if modal || diary || block_pointer {
                ui.refresh_windows(&replay);
            }
        }
        let unfocused = (cfg!(windows) || desktop.as_ref().is_some_and(|ui| ui.sakura_windows()))
            && !screen.window.is_active();
        let mouse = screen.mouse().filter(|_| !unfocused);
        let (left, right) = screen.buttons(mouse.is_some());
        // A passive X11 grab has its own queue, independent of minifb.
        // Never feed the tail of an abandoned gesture to another control.
        if unfocused || pointer_cancelled {
            if let Some(p) = &mut pointer {
                p.cancel();
            }
            if let Some(ui) = &mut desktop {
                ui.cancel_pointer();
            }
            pointer_cancelled = unfocused || left || right;
        }
        let (left, right) = (left && !pointer_cancelled, right && !pointer_cancelled);
        if let Some(pointer) = &mut pointer {
            pointer.set_view(screen.viewport());
        }
        let delta = screen.window.get_scroll_wheel().map_or(0., |(_, y)| y);
        let anchor = mouse.filter(|&p| {
            !modal
                && !diary
                && !block_pointer
                && !left
                && !right
                && desktop.as_ref().is_none_or(|ui| ui.zoom_target(p, &replay))
        });
        if let (Some(p), Some(inward)) = (anchor, wheel.sample(delta, anchor.is_some())) {
            camera.zoom_at(world, camera.zoom().step(inward), p);
            audio.set_camera_zoom(camera.zoom());
        }
        audio.pointer(left && mouse.is_some());
        if modal {
            let ui = desktop.as_mut().unwrap();
            if let Some(p) = &mut pointer {
                p.right_events(&screen.window, right, |pos, down| {
                    file_action = file_action.or_else(|| ui.files_input(Some(pos), left, down));
                });
            }
            file_action = file_action.or_else(|| ui.files_input(mouse, left, right));
            if let Some(action) = file_action {
                let transfer = matches!(action, FileAction::Use(_));
                let pending = transfer
                    && controls.has_inputs()
                    && ui.files.as_ref().unwrap().mode == FileMode::Save;
                if transfer && !pending {
                    // Show Gold's centered wait cursor during the synchronous
                    // transaction. Automatic saves never capture the pointer.
                    ui.files.as_mut().unwrap().waiting = true;
                    let cycle = ((now - started).as_millis() / 150) as usize;
                    let frame = scene.draw_play(
                        camera,
                        cycle,
                        &replay,
                        sprites.as_ref().unwrap(),
                        workers.as_ref().unwrap(),
                        ui,
                    );
                    screen.present(frame)?;
                    ui.files.as_mut().unwrap().waiting = false;
                }
                let d = ui.files.as_mut().unwrap();
                let result = if pending {
                    d.message = "save.pending".into();
                    Ok(ResultAction::Stay)
                } else {
                    files.action(d, action, &mut replay, economy)
                };
                match result {
                    Ok(ResultAction::Stay) => {}
                    Err(e) => {
                        audio.cue(59);
                        eprintln!("Save/load: {e}");
                        d.message = files::message(&e);
                    }
                    Ok(ResultAction::Load(source, save)) => {
                        let external = files.external_map(&save);
                        match startup::Candidate::load(
                            root,
                            &source,
                            *save,
                            external,
                            &visuals,
                            audio.language(),
                            (size, audio.display().ui_scale),
                        ) {
                            Err(err) => {
                                audio.cue(59);
                                eprintln!("Save/load: {err}");
                                d.message = "save.load_error".into();
                            }
                            Ok(candidate) => {
                                if let Err(err) = save_report(&scene) {
                                    eprintln!("Asset report failed: {err}");
                                }
                                // No further I/O or fallible validation after this
                                // point. The renderer only borrows validated inputs.
                                replacement = candidate.prepared;
                                replay = replacement.take().expect("new candidate");
                                world = replay.world();
                                gfx = candidate.graphics;
                                scene = Renderer::with_resolution(world, &gfx, size);
                                files = candidate.files;
                                sprites = Some(candidate.sprites);
                                workers = Some(candidate.workers);
                                desktop = Some(candidate.desktop);
                                if filter != Coverage::Off {
                                    scene.set_coverage(
                                        filter,
                                        sprites.as_ref(),
                                        workers.as_ref(),
                                        desktop.as_ref(),
                                    );
                                }
                                desktop.as_mut().unwrap().set_audio(audio.controls());
                                economy = candidate.economy;
                                home = home_camera(
                                    &replay,
                                    size,
                                    replay.logistics().unwrap().depot().position,
                                );
                                camera = home.with_zoom(camera.zoom());
                                name = candidate
                                    .path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                title = format!(
                                    "{DISPLAY_NAME}  |  {SUBTITLE}  |  Native  |  {name}  |  {} x {}",
                                    world.width(),
                                    world.height()
                                );
                                println!(
                                    "Loaded {} tick={}",
                                    candidate.path.display(),
                                    replay.simulation().ticks()
                                );
                                dismiss_pending = false;
                                recorded = false;
                                block_pointer = true;
                                controls = construction::Controls::default();
                                pacer = Pacer::default();
                                throughput = Throughput::default();
                                audio.reset(&replay, true);
                                // Discard keystrokes queued while the old desktop
                                // was showing the synchronous loading cursor.
                                screen.drain_input();
                                screen.take_presses();
                                last_status.clear();
                                last_mouse = None;
                                pan_fraction = 0;
                                started = Instant::now();
                                last = started;
                                fps_start = started;
                                frames = 0;
                                fps = 0;
                                notice = Some((started, "host.loaded"));
                                continue 'display;
                            }
                        }
                    }
                    Ok(outcome) => {
                        ui.files = None;
                        block_pointer = true;
                        if matches!(outcome, ResultAction::Saved) {
                            files.capture(
                                &replay,
                                camera,
                                size,
                                &gfx,
                                (sprites.as_ref().unwrap(), workers.as_ref().unwrap()),
                                ((now - started).as_millis() / 150) as usize,
                            );
                            notice = Some((now, "host.saved"));
                        }
                    }
                }
            }
        } else if diary || desktop.as_ref().is_some_and(|ui| ui.show_winner(&replay)) {
            let ui = desktop.as_mut().unwrap();
            let won = replay.campaign().unwrap().final_diary();
            let mut input = |at, down| {
                if diary {
                    ui.diary_input(at, left, down, won)
                } else {
                    ui.winner_input(at, left, down)
                }
            };
            let mut answer = None;
            if let Some(p) = &mut pointer {
                p.right_events(&screen.window, right, |pos, down| {
                    let reply = input(Some(pos), down);
                    answer = answer.or(reply);
                });
            }
            match answer.or_else(|| input(mouse, right)) {
                Some(true) => break 'display,
                Some(false) if !diary => ui.close_winner(),
                Some(false) => dismiss_pending = true,
                None => {}
            }
            block_pointer = true;
        } else if block_pointer {
            if let Some(p) = &mut pointer {
                p.right_events(&screen.window, right, |_, _| {});
            }
            block_pointer = left || right;
        } else if let (Some(ui), Some(flags)) = (&mut desktop, &sprites) {
            let grabbed = pointer.as_mut().is_some_and(|pointer| {
                pointer.right_events(&screen.window, right, |p, right| {
                    let command = ui.input(&replay, &mut camera, flags, Some(p), left, right);
                    debug_assert!(command.is_none());
                })
            });
            if !grabbed {
                if let Some(cmd) = ui.input(&replay, &mut camera, flags, mouse, left, right) {
                    if accept_mouse_command(&cmd, paused) {
                        controls.mouse(cmd, &replay);
                    }
                }
            }
            if !paused && !lost {
                if let Some(cmd) = ui.read_post(&replay) {
                    controls.mouse(cmd, &replay);
                }
            }
            let request = ui.host_request();
            audio.update(ui.audio(), request == Some(HostRequest::RestartMusic));
            if ui.take_roll() {
                audio.cue(63);
            }
            match request {
                Some(HostRequest::Files(mode)) => {
                    ui.open_files(files.open(mode));
                    notice = None;
                }
                Some(HostRequest::Language) => {
                    match InterfaceArt::for_player(
                        root,
                        &gfx,
                        ui.language().other(),
                        replay.campaign(),
                    ) {
                        Ok(art) => {
                            ui.change_language(art);
                            scene.invalidate_language();
                            if filter != Coverage::Off {
                                scene.set_coverage(filter, Some(flags), workers.as_ref(), Some(ui));
                            }
                            audio.set_language(ui.language());
                        }
                        Err(e) => eprintln!("Cannot switch language: {e}"),
                    }
                }
                Some(HostRequest::Scale) => {
                    ui.set_ui_scale(ui.ui_scale().next());
                    audio.set_ui_scale(ui.ui_scale());
                }
                Some(HostRequest::Leave) => {
                    save_report(&scene)?;
                    return Ok(Exit::Menu);
                }
                _ => {}
            }
            ui.fit_ui(diary);
            ui.reposition_pointer(|p| pointer.as_ref().is_some_and(|cursor| cursor.move_to(p)));
        } else if left {
            if let (Some((ax, ay)), Some((bx, by))) = (last_mouse, mouse) {
                camera.pan_screen(world, ax - bx, ay - by);
            }
            last_mouse = mouse;
        } else {
            last_mouse = None;
        }
        if let Some(ui) = &mut desktop {
            ui.fit_ui(diary);
            ui.set_cancel_pending(controls.cancel_pending());
        }
        if let Some(l) = replay.logistics() {
            let text = |key| desktop.as_ref().map_or("", |ui| ui.host_text(key));
            let flash = notice
                .filter(|(t, _)| now.duration_since(*t) < Duration::from_secs(2))
                .map_or("", |(_, key)| text(key));
            let status = if interactive && !overlay {
                let state = if paused { text("host.paused") } else { "" };
                let gap = if paused { "  " } else { "" };
                format!(
                    "{state}{gap}{}×  {flash}{}",
                    speed.factor(),
                    throughput.warning
                )
            } else {
                let status = if let Some(d) = desktop.as_ref().and_then(|ui| ui.files.as_ref()) {
                    let slot = d
                        .focused()
                        .map(|n| format!("SLOT {} ", n + 1))
                        .unwrap_or_default();
                    let pause = if paused { "PAUSED  " } else { "" };
                    let message = if d.message.is_empty() {
                        ""
                    } else {
                        text(&d.message)
                    };
                    format!("{pause}{:?}  |  {slot}{message}", d.mode)
                } else if diary {
                    if paused {
                        "TAGEBUCH   PAUSED   P TO RESUME"
                    } else {
                        "TAGEBUCH   ENTER"
                    }
                    .to_owned()
                } else if interactive && paused && controls.cancel_pending() {
                    "PAUSED   DRAFT CANCELLATION QUEUED   P TO RESUME".to_owned()
                } else if interactive && paused {
                    "PAUSED   P TO RESUME".to_owned()
                } else if economy
                    || l.buildings().any(|b| {
                        !matches!(
                            b.kind,
                            coloniae::logistics::BuildingKind::Woodcutter
                                | coloniae::logistics::BuildingKind::Sawmill
                        )
                    })
                {
                    construction::economy_status(l)
                } else if timber || l.buildings().next().is_some() {
                    construction::timber_status(l, paused)
                } else {
                    construction::status(l, paused, demo)
                };
                let campaign = replay.campaign().map_or(String::new(), |c| {
                    if let Some(key) = c.native_key() {
                        return format!("{}/{} {:?}  ", key.campaign, key.mission, c.result());
                    }
                    if c.is_free() {
                        return format!("FREE {:?}  ", c.result());
                    }
                    format!(
                        "{} {} {:?}  ",
                        if c.world_mode() { "WORLD" } else { "ROM" },
                        c.chapter(),
                        c.result()
                    )
                });
                format!(
                    "{}X  {campaign}{status} {flash}{}",
                    speed.factor(),
                    throughput.warning
                )
            };
            if status != last_status {
                screen.window.set_title(&format!("{title}  |  {status}"));
                println!("tick {}  {status}", l.tick());
                last_status = status;
            }
        }

        if now - fps_start >= Duration::from_secs(1) {
            fps = (f64::from(frames) / (now - fps_start).as_secs_f64()).round() as u32;
            frames = 0;
            fps_start = now;
        }
        // Two presentation-only color cycles, one step per nine nominal IRQs.
        let cycle = ((now - started).as_millis() / 150) as usize;
        if desktop.is_none() && filter != Coverage::Off {
            scene.coverage_cursor(mouse);
        }
        ambient += elapsed.min(Duration::from_millis(250));
        scene.ambient_time(ambient);
        scene.motion_substep(pacer.substep());
        let sim = replay.simulation();
        let rgb = if let (Some(sprites), Some(art)) = (&sprites, &workers) {
            if let Some(ui) = &desktop {
                let frame =
                    scene.draw_live_indexed(camera, cycle, &replay, (sprites, art), ui, || {
                        if unfocused {
                            None
                        } else {
                            pointer.as_ref().and_then(pointer::Pointer::position)
                        }
                    });
                if overlay {
                    Some(frame.into_rgb())
                } else {
                    screen.present_live(frame)?;
                    None
                }
            } else {
                Some(scene.draw_settlement(camera, cycle, &replay, sprites, art))
            }
        } else if let Some(sprites) = &sprites {
            Some(scene.draw_roads(camera, sim.animation(), cycle, replay.network(), sprites))
        } else {
            Some(scene.draw(camera, sim.animation(), cycle))
        };
        if let Some(frame) = rgb {
            let output = if overlay {
                scene.present_status(camera, sim.ticks(), fps, &last_status)
            } else {
                frame
            };
            screen.present(output)?;
        }
        audio.poses(scene.cues(), paused || diary || lost);
        frames += 1;
    }
    save_report(&scene)?;
    let center = camera.selected(world, replay.network());
    println!(
        "{name}  ticks={}  fps={fps}  center=({}, {})",
        replay.simulation().ticks(),
        center.x,
        center.y
    );
    Ok(if !screen.window.is_open() {
        Exit::Quit
    } else if let Some(c) = replay
        .campaign()
        .filter(|c| !c.is_free() && c.result() == ResultState::Victory)
    {
        if c.native_key().is_some() {
            Exit::Back
        } else {
            Exit::Won(c.world_mode(), c.chapter())
        }
    } else {
        Exit::Back
    })
}

fn inspect_node(
    path: &std::path::Path,
    world: &coloniae::world::World,
    rules: &WorldRules,
    node: Node,
) {
    let n = world.wrap(node);

    let q = Queries::new(world, rules);
    let t = q.terrain(n);
    println!(
        "{} ({}, {}) elevation={} slope={} blocked={} owner={:?}",
        path.display(),
        n.x,
        n.y,
        world.elevation(n),
        world.slope(n),
        world.blocked(n),
        world.owner(n)
    );
    println!(
        "harbor={} mountain_road={} border={} object={:#06x}",
        world.harbor(n),
        world.mountain_road(n),
        world.border(n),
        world.object(n)
    );
    println!("triangles={:?} grounds={:?}", world.triangles(n), t.0);
    let site = q.site(n);
    println!(
        "stored={:#04x} computed={:#04x} {site:?}",
        world.get(Layer::Sites, n),
        site.encoded()
    );
    for d in Direction::ALL {
        println!("{d:?} {:?}", t.edge(d));
    }
}

#[test]
fn v_preserves_pause_and_fractional_time_across_transitions() {
    let mut speed = Speed::default();
    let mut clock = Pacer::default();
    assert_eq!(clock.advance(Duration::from_millis(59)), 0);
    speed.toggle(true);
    assert_eq!(speed, Speed::Normal);
    speed.toggle(false);
    assert_eq!(speed, Speed::Double);
    speed.toggle(true);
    assert_eq!(speed, Speed::Double);
    assert_eq!(clock.advance(Duration::from_millis(33) * speed.factor()), 1);
    assert_eq!(clock.advance(Duration::from_secs(1) * speed.factor()), 8);
    for expected in [4, 8, 16, 1] {
        speed.toggle(false);
        assert_eq!(speed.factor(), expected);
        speed.toggle(true);
        assert_eq!(speed.factor(), expected);
    }
    assert_eq!(clock.advance(Duration::ZERO), 8);
    assert_eq!(clock.advance(Duration::ZERO), 0);
    speed = Speed::Fast;
    speed.toggle(false);
    assert_eq!(speed, Speed::Normal);
}

#[test]
#[ignore = "requires German Gold or English GOG game files"]
fn playback_changes_keep_every_economy_tick_and_resource() {
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut a = Map::load(&root.join(economy_path(&root))).unwrap();
    let mut b = Map::load(&root.join(economy_path(&root))).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut fixed =
        Replay::with_hq(&mut a.world, &rules, a.start.unwrap(), stock.clone(), 1234).unwrap();
    let mut variable =
        Replay::with_hq(&mut b.world, &rules, b.start.unwrap(), stock, 1234).unwrap();
    for r in [&mut fixed, &mut variable] {
        schedule_economy(r).unwrap();
    }
    let mut clock = Pacer::default();
    let mut speed = Speed::Normal;
    let mut simulated = Duration::ZERO;
    for i in 0..4096 {
        if i % 17 == 0 {
            speed.toggle(false);
        }
        let delta = Duration::from_millis([1307, 9, 83, 367, 41, 97][i % 6]) * speed.factor();
        simulated += delta;
        let mut batch = clock.advance(delta);
        while batch > 0 {
            for _ in 0..batch {
                assert_eq!(fixed.step(), variable.step());
            }
            batch = clock.advance(Duration::ZERO);
        }
        assert_eq!(
            variable.simulation().ticks(),
            (simulated.as_millis() / 125) as u64
        );
    }
    assert!(fixed.checkpoint() == variable.checkpoint());
    assert!(variable.logistics().unwrap().production_stats().tools > 0);
}

#[test]
fn shortcuts_capture_modifiers_and_leave_plain_controls_alone() {
    for (key, mode) in [(Key::F1, FileMode::Load), (Key::F2, FileMode::Save)] {
        assert_eq!(Press::Game(key).resolve(false), Press::Files(mode));
        assert_eq!(Press::Game(key).resolve(true), Press::Game(key));
        assert_eq!(Press::Files(mode).resolve(true), Press::Files(mode));
    }
    let mut keys = KeyEvents::default();
    for k in [Key::LeftCtrl, Key::S, Key::O] {
        keys.set_key_state(k, true);
    }
    for k in [Key::LeftCtrl, Key::S, Key::O] {
        keys.set_key_state(k, false);
    }
    for k in [Key::S, Key::V, Key::F6, Key::LeftAlt, Key::W] {
        keys.set_key_state(k, true);
    }
    assert_eq!(
        *keys.presses.borrow(),
        [
            Press::Game(Key::LeftCtrl),
            Press::Files(FileMode::Save),
            Press::Files(FileMode::Load),
            Press::Game(Key::S),
            Press::Game(Key::V),
            Press::Game(Key::F6),
            Press::Game(Key::LeftAlt),
            Press::CloseFiles,
        ]
    );
}

#[test]
fn slow_redraw_drains_multiple_batches_and_reports_lag() {
    let mut p = Pacer::default();
    p.accrue(Duration::from_millis(16 * 250));
    let mut n = 0;
    pump(&mut p, || n += 1);
    assert_eq!(n, 32);
    let mut rates = Throughput::default();
    let now = Instant::now();
    rates.observe(now, 0, Speed::Fast, false, 0, 0);
    rates.observe(
        now + Duration::from_secs(3),
        192,
        Speed::Fast,
        false,
        192,
        4,
    );
    assert!(rates.warning.contains("64.0/128") && rates.warning.contains("debt=192"));
    rates.observe(now + Duration::from_secs(4), 192, Speed::Fast, true, 192, 4);
    assert!(rates.warning.is_empty());
}

#[test]
#[ignore = "requires German Gold or English GOG game files"]
fn all_playback_rates_and_reload_pairs_match_the_same_tick() {
    use coloniae::sim::replay::{save::Save, Stamp};
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join(economy_path(&root))).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut live = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 481).unwrap();
    schedule_economy(&mut live).unwrap();
    live.schedule(
        Stamp {
            tick: 12000,
            sequence: 4,
        },
        Command::DrawForTest,
    )
    .unwrap();
    let snap = |r: &Replay<'_>| {
        Save::capture(r, economy_path(&root), Scenario::Economy)
            .unwrap()
            .encode()
            .unwrap()
    };
    let start = snap(&live);
    let play = |run: &mut Replay<'_>, speed: Speed, n: u64| {
        let mut p = Pacer::default();
        let mut events = Vec::new();
        // Four redraws per second, including more than one 8-tick batch.
        for _ in 0..n / (u64::from(speed.factor()) * 2) {
            p.accrue(Duration::from_millis(250) * speed.factor());
            while p.due() > 0 {
                pump(&mut p, || events.extend(run.step()));
            }
        }
        events
    };
    let before = play(&mut live, Speed::Normal, 9216);
    let halfway = live.checkpoint();
    let after = play(&mut live, Speed::Normal, 3072);
    let rates = [
        Speed::Normal,
        Speed::Double,
        Speed::Quadruple,
        Speed::Eight,
        Speed::Fast,
    ];
    for a in rates {
        let mut first = Save::decode(&start).unwrap().resume(&live).unwrap();
        assert_eq!(play(&mut first, a, 9216), before);
        assert_eq!(first.checkpoint(), halfway);
        let saved = snap(&first);
        for b in rates {
            let mut next = Save::decode(&saved).unwrap().resume(&live).unwrap();
            assert_eq!(play(&mut next, b, 3072), after);
            assert_eq!(next.checkpoint(), live.checkpoint());
            assert_eq!(snap(&next), snap(&live));
        }
    }
    assert_eq!(live.simulation().ticks(), 12288);
}

#[test]
fn diary_pause_returns_unrun_steps_and_fraction_to_the_host() {
    use coloniae::sim::TICK;
    let mut clock = Pacer::default();
    clock.accrue(TICK * 9 + TICK / 2);
    let mut done = 0;
    pump_until(&mut clock, || {
        done += 1;
        done == 3
    });
    assert_eq!(done, 3);
    assert_eq!(clock.due(), 6);
    clock.accrue(TICK / 2);
    assert_eq!(clock.due(), 7);
}
