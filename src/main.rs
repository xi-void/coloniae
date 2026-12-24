#![forbid(unsafe_code)]
mod construction;
mod pointer;
use minifb::{InputCallback, Key, MouseButton, MouseMode, Window, WindowOptions};
use settlers2_rs::assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers};
use settlers2_rs::logistics::{
    schedule_delivery, schedule_economy, schedule_timber, GoldStart, Stock, ECONOMY_MAP,
};
use settlers2_rs::render::{Camera, Interface, Renderer, HEIGHT, WIDTH};
use settlers2_rs::roads::Edit;
use settlers2_rs::sim::{
    replay::{Command, Replay},
    Pacer,
};
use settlers2_rs::world::{Direction, Layer, Node, Queries, WorldRules};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::env;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

// A press and release can both arrive during one redraw. Capture the X11
// event order before the library reduces it to the final set of held keys.
#[derive(Default)]
struct KeyEvents {
    held: BTreeSet<Key>,
    presses: Rc<RefCell<Vec<Key>>>,
}

impl InputCallback for KeyEvents {
    fn add_char(&mut self, _: u32) {}

    fn set_key_state(&mut self, key: Key, down: bool) {
        if !down {
            self.held.remove(&key);
        } else if self.held.insert(key) {
            self.presses.borrow_mut().push(key);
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
        [Key::Key3, Key::Key3, Key::F, Key::Key5, Key::C]
    );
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
    if let Err(e) = run() {
        eprintln!("settlers2-rs: {e}");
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
    Diagnostic,
}
impl Speed {
    fn toggle(&mut self, paused: bool) {
        if !paused {
            *self = if *self == Self::Normal {
                Self::Double
            } else {
                Self::Normal
            };
        }
    }
    fn factor(self) -> u32 {
        match self {
            Self::Normal => 1,
            Self::Double => 2,
            Self::Diagnostic => 16,
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let mut root = env::var_os("S2_DATA").map(PathBuf::from);
    let mut inspect = None;
    let mut roads = false;
    let mut hq = false;
    let mut demo = false;
    let mut timber = false;
    let mut economy = false;
    let mut speed = Speed::Normal;
    let mut map_file: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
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
            Some("--help" | "-h") => {
                println!("settlers2-rs [--data DIR] [--map FILE] [--inspect X Y | --roads | --play | --hq | --delivery | --timber | --economy]\n\
                DIR defaults to S2_DATA or ~/Games/siedler2. FILE is absolute or relative to DIR.\n\
                --inspect prints a wrapped node and local site checks without opening a window.\n\
                --roads assigns unclaimed land to player 0 in memory for construction tests.\n\
                --timber opens the MISS200 timber chain. Enter starts, Space pauses, Tab toggles 16x playback.\n\
                With F3 diagnostics, C starts a woodcutter and M a sawmill on the selected site.\n\
                --delivery opens the MISS200 demo. Enter starts, Space pauses or resumes.\n\
                --economy starts AKARTE07 with a planned road network and twelve workplaces. Tab toggles 16x.\n\
                Use M (diagnostics off) or the second panel button for the main menu. Distribution (F4) is at top left and tools at top right.\n\
                --play or --hq starts a Roman HQ. Left-click terrain, buildings, flags and roads.\n\
                Right-click closes windows. Right drag pans. Space toggles Bauhilfe. P pauses. V toggles 1x/2x. Escape closes a menu or cancels a draft before exit.\n\
                Cancelling while paused queues the cancellation until you resume. B requests a board.\n\
                F place/finish, R land, F6 water, 1..6 move/extend E SE SW W NW NE.\n\
                Backspace undo, X cancel, Delete remove, T walk or G ware between two flags.\n\
                Pan with arrow keys or WASD (left drag outside --play/--hq). Home returns to the start. F3 toggles diagnostics. Escape exits.");
                return Ok(());
            }
            _ => {
                return Err(
                    format!("unknown argument {} (try --help)", arg.to_string_lossy()).into(),
                )
            }
        }
    }
    let root = root
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join("Games/siedler2")))
        .ok_or("supply the German Gold installation with --data DIR")?;
    if [roads, hq, demo, timber, economy, inspect.is_some()]
        .into_iter()
        .filter(|x| *x)
        .count()
        > 1
    {
        return Err(
            "select one of --inspect, --roads, --play/--hq, --economy, --timber or --delivery"
                .into(),
        );
    }
    let map_file = map_file.unwrap_or_else(|| {
        PathBuf::from(if economy {
            ECONOMY_MAP
        } else {
            "DATA/MAPS/MISS200.WLD"
        })
    });
    if (demo || timber) && !map_file.ends_with("DATA/MAPS/MISS200.WLD") {
        return Err("Both demos use the default MISS200 map. Use --hq for other maps.".into());
    }
    if economy {
        if !map_file.ends_with(ECONOMY_MAP) {
            return Err("--economy requires AKARTE07. Use --play for other maps.".into());
        }
        hq = true;
    }
    let interactive = hq;
    hq |= demo || timber;
    let path = root.join(map_file);
    let mut map = Map::load(&path)?;
    if roads {
        map.world = map.world.with_fixture_owner(0).unwrap();
    }
    let sprites = if roads || hq {
        Some(FlagSprites::load(&root, map.set)?)
    } else {
        None
    };
    let world = &map.world;
    if let Some(node) = inspect {
        let rules = WorldRules::load(&root)?;
        inspect_node(&path, world, &rules, node);
        return Ok(());
    }
    let gfx = Graphics::load(&root, map.set)?;
    let start = map.start.unwrap_or(Node {
        x: world.width() / 2,
        y: world.height() / 2,
    });
    let mut replay = if hq {
        let stock = GoldStart::load(&root, Stock::Normal)?;
        Replay::with_hq(
            &mut map.world,
            gfx.rules(),
            map.start.ok_or("map has no valid player start")?,
            stock,
            1234,
        )
        .map_err(|e| format!("HQ placement failed at {start:?} ({e:?})"))?
    } else {
        Replay::new(Queries::new(&map.world, gfx.rules()), 1234)
    };
    let world = replay.world();
    let workers = if hq {
        Some(Workers::load(&root, &gfx, sprites.as_ref().unwrap())?)
    } else {
        None
    };
    let home = Camera::at(
        world,
        if let Some(l) = replay.logistics() {
            replay.network().flag(l.depot().flag).unwrap().position
        } else {
            start
        },
    );
    let mut desktop = if interactive {
        Some(Interface::new(InterfaceArt::load(&root, &gfx)?))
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
    if economy {
        schedule_economy(&mut replay)?;
        // Apply the planned layout before host input can share the first tick.
        for edit in replay.step() {
            use settlers2_rs::sim::replay::Outcome;
            if !matches!(
                edit.outcome,
                Outcome::Build(Ok(_)) | Outcome::Found(Ok(_)) | Outcome::Adjusted(Some(_))
            ) {
                return Err(format!("invalid settlement plan: {edit:?}").into());
            }
        }
    }
    let mut camera = home;
    let mut scene = Renderer::new(world, &gfx);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let title = format!(
        "Settlers2-RS  |  M007  |  {name}  |  {} x {}",
        world.width(),
        world.height()
    );
    let mut window = Window::new(&title, WIDTH, HEIGHT, WindowOptions::default())?;
    window.set_target_fps(60);
    let mut pointer = if interactive {
        window.set_cursor_visibility(false);
        pointer::Pointer::connect(&window)
    } else {
        None
    };
    let events = KeyEvents::default();
    let presses = Rc::clone(&events.presses);
    window.set_input_callback(Box::new(events));
    let mut controls = construction::Controls::default();
    let mut last_status = String::new();
    if roads {
        window.set_title(&format!(
            "{title}  |  Roads fixture  |  F flag, R land, F6 water, 1-6 direction"
        ));
    }
    let mut pacer = Pacer::default();
    let mut due = 0;
    let mut overlay = !interactive;
    let mut last_mouse = None;
    let mut pan_fraction = 0u128;
    let started = Instant::now();
    let mut last = started;
    let mut fps_start = started;
    let (mut frames, mut fps) = (0u32, 0u32);
    'display: while window.is_open() {
        let now = Instant::now();
        let elapsed = now - last;
        last = now;
        if !paused {
            due = pacer.advance(elapsed.saturating_mul(speed.factor()));
        }
        for key in presses.borrow_mut().drain(..) {
            match key {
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
                    speed = if speed == Speed::Diagnostic {
                        Speed::Normal
                    } else {
                        Speed::Diagnostic
                    }
                }
                Key::Space if hq => paused = !paused,
                Key::Enter if hq => paused = false,
                Key::Home => camera = home,
                Key::F3 => overlay = !overlay,
                Key::F4 if interactive => desktop.as_mut().unwrap().toggle_priorities(),
                Key::M if interactive && !overlay => desktop.as_mut().unwrap().toggle_main(),
                _ if roads
                    || (hq
                        && !paused
                        && (!demo || replay.simulation().ticks() >= 15)
                        && (!timber || replay.simulation().ticks() >= 21)) =>
                {
                    if let Some(ui) = &mut desktop {
                        ui.dismiss();
                    }
                    controls.input(key)
                }
                _ => {}
            }
        }
        // A pause and a cancellation can arrive in one redraw. Retain the
        // already accrued ticks until the player explicitly resumes.
        let batch = if paused { 0 } else { std::mem::take(&mut due) };
        for _ in 0..batch {
            if let Some(message) = controls.tick(&mut replay, world, &mut camera) {
                let (flags, segments) = replay.network().counts();
                let status = format!("Flags {flags}  |  Roads {segments}  |  {message}");
                window.set_title(&format!("{title}  |  {status}"));
                println!("{status}");
            }
        }

        let pressed = |a, b| i32::from(window.is_key_down(a) || window.is_key_down(b));
        let horizontal = pressed(Key::Right, Key::D) - pressed(Key::Left, Key::A);
        let vertical = pressed(Key::Down, Key::S) - pressed(Key::Up, Key::W);
        // Only camera input is limited after a long window stall.
        pan_fraction += elapsed.min(Duration::from_millis(100)).as_nanos() * 420;
        let distance = (pan_fraction / 1_000_000_000) as i32;
        pan_fraction %= 1_000_000_000;
        camera.pan(world, horizontal * distance, vertical * distance);
        if let Some(ui) = &mut desktop {
            ui.set_accelerated(speed != Speed::Normal);
        }
        let mouse = window
            .get_mouse_pos(MouseMode::Discard)
            .map(|(x, y)| (x as i32, y as i32));
        let left = window.get_mouse_down(MouseButton::Left);
        if let (Some(ui), Some(flags)) = (&mut desktop, &sprites) {
            let grabbed = pointer.as_mut().is_some_and(|pointer| {
                pointer.right_events(|p, right| {
                    let command = ui.input(&replay, &mut camera, flags, Some(p), left, right);
                    debug_assert!(command.is_none());
                })
            });
            if !grabbed {
                if let Some(cmd) = ui.input(
                    &replay,
                    &mut camera,
                    flags,
                    mouse,
                    left,
                    window.get_mouse_down(MouseButton::Right),
                ) {
                    if !paused
                        || matches!(
                            cmd,
                            Command::Build {
                                edit: Edit::Cancel,
                                ..
                            }
                        )
                    {
                        controls.mouse(cmd, &replay);
                    } else {
                        window
                            .set_title(&format!("{title}  |  Paused, P to resume before building"));
                    }
                }
            }
            ui.reposition_pointer(|p| pointer.as_ref().is_some_and(|cursor| cursor.move_to(p)));
        } else if left {
            if let (Some((ax, ay)), Some((bx, by))) = (last_mouse, mouse) {
                camera.pan(world, ax - bx, ay - by);
            }
            last_mouse = mouse;
        } else {
            last_mouse = None;
        }
        if let Some(l) = replay.logistics() {
            let status = if interactive && paused && controls.cancel_pending() {
                "PAUSED   DRAFT CANCELLATION QUEUED   P TO RESUME".to_owned()
            } else if interactive && paused {
                "PAUSED   P TO RESUME".to_owned()
            } else if economy
                || l.buildings().any(|b| {
                    !matches!(
                        b.kind,
                        settlers2_rs::logistics::BuildingKind::Woodcutter
                            | settlers2_rs::logistics::BuildingKind::Sawmill
                    )
                })
            {
                construction::economy_status(l)
            } else if timber || l.buildings().next().is_some() {
                construction::timber_status(l, paused)
            } else {
                construction::status(l, paused, demo)
            };
            let status = format!("{}X  {status}", speed.factor());
            if status != last_status {
                window.set_title(&format!("{title}  |  {status}"));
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
        let sim = replay.simulation();
        let frame = if let (Some(sprites), Some(art)) = (&sprites, &workers) {
            if let Some(ui) = &desktop {
                scene.draw_play(camera, cycle, &replay, sprites, art, ui)
            } else {
                scene.draw_settlement(camera, cycle, &replay, sprites, art)
            }
        } else if let Some(sprites) = &sprites {
            scene.draw_roads(camera, sim.animation(), cycle, replay.network(), sprites)
        } else {
            scene.draw(camera, sim.animation(), cycle)
        };
        let output = if overlay {
            scene.present_status(camera, sim.ticks(), fps, &last_status)
        } else {
            frame
        };
        window.update_with_buffer(output, WIDTH, HEIGHT)?;
        frames += 1;
    }
    let center = camera.selected(world, replay.network());
    println!(
        "{name}  ticks={}  fps={fps}  center=({}, {})",
        replay.simulation().ticks(),
        center.x,
        center.y
    );
    Ok(())
}

fn inspect_node(
    path: &std::path::Path,
    world: &settlers2_rs::world::World,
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
    speed.toggle(false);
    assert_eq!(speed, Speed::Normal);
    assert_eq!(clock.advance(Duration::ZERO), 8);
    assert_eq!(clock.advance(Duration::ZERO), 0);
    speed = Speed::Diagnostic;
    speed.toggle(false);
    assert_eq!(speed, Speed::Normal);
}

#[test]
#[ignore = "requires German Gold game files"]
fn playback_changes_keep_every_economy_tick_and_resource() {
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut a = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let mut b = Map::load(&root.join(ECONOMY_MAP)).unwrap();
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
