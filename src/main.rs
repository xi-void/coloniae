#![forbid(unsafe_code)]
mod construction;
mod pointer;
use minifb::{InputCallback, Key, MouseButton, MouseMode, Window, WindowOptions};
use settlers2_rs::assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers};
use settlers2_rs::logistics::{schedule_delivery, schedule_timber, GoldStart, Stock};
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

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let mut root = env::var_os("S2_DATA").map(PathBuf::from);
    let mut inspect = None;
    let mut roads = false;
    let mut hq = false;
    let mut demo = false;
    let mut timber = false;
    let mut fast = false;
    let mut map_file = PathBuf::from("DATA/MAPS/MISS200.WLD");
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--roads") => roads = true,
            Some("--delivery") => demo = true,
            Some("--timber") => timber = true,
            Some("--hq" | "--play") => hq = true,
            Some("--data") => {
                root = Some(
                    args.next()
                        .ok_or("--data requires the installation directory")?
                        .into(),
                )
            }
            Some("--map") => map_file = args.next().ok_or("--map requires a WLD path")?.into(),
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
                println!("settlers2-rs [--data DIR] [--map FILE] [--inspect X Y | --roads | --play | --hq | --delivery | --timber]\n\
                DIR defaults to S2_DATA or ~/Games/siedler2. FILE is absolute or relative to DIR.\n\
                --inspect prints a wrapped node and local site checks without opening a window.\n\
                --roads assigns unclaimed land to player 0 in memory for construction tests.\n\
                --timber opens the MISS200 timber chain. Enter starts, Space pauses, Tab toggles 16x playback.\n\
                C starts a woodcutter, M a sawmill on the selected site in HQ mode.\n\
                --delivery opens the MISS200 demo. Enter starts, Space pauses or resumes.\n\
                --play or --hq starts a Roman HQ. Left-click terrain, buildings, flags and roads.\n\
                Right drag pans. Space toggles Bauhilfe. P pauses. Escape closes a menu or cancels a draft before exit.\n\
                Cancelling while paused queues the cancellation until you resume. B requests a board.\n\
                F place/finish, R land, V water, 1..6 move/extend E SE SW W NW NE.\n\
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
    if [roads, hq, demo, timber, inspect.is_some()]
        .into_iter()
        .filter(|x| *x)
        .count()
        > 1
    {
        return Err("select one of --inspect, --roads, --play/--hq, --timber or --delivery".into());
    }
    if (demo || timber) && !map_file.ends_with("DATA/MAPS/MISS200.WLD") {
        return Err("Both demos use the default MISS200 map. Use --hq for other maps.".into());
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
    let mut camera = home;
    let mut scene = Renderer::new(world, &gfx);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let title = format!(
        "Settlers2-RS  |  M006  |  {name}  |  {} x {}",
        world.width(),
        world.height()
    );
    let mut window = Window::new(&title, WIDTH, HEIGHT, WindowOptions::default())?;
    window.set_target_fps(60);
    let pointer = if interactive {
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
            "{title}  |  Roads fixture  |  F flag, R land, V water, 1-6 direction"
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
            due = pacer.advance(if fast {
                elapsed.saturating_mul(16)
            } else {
                elapsed
            });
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
                Key::Tab if hq => fast = !fast,
                Key::Space if hq => paused = !paused,
                Key::Enter if hq => paused = false,
                Key::Home => camera = home,
                Key::F3 => overlay = !overlay,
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
        let mouse = window
            .get_mouse_pos(MouseMode::Discard)
            .map(|(x, y)| (x as i32, y as i32));
        let left = window.get_mouse_down(MouseButton::Left);
        if let (Some(ui), Some(flags)) = (&mut desktop, &sprites) {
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
                    window.set_title(&format!("{title}  |  Paused, P to resume before building"));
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
            } else if timber || l.buildings().next().is_some() {
                construction::timber_status(l, paused, fast)
            } else {
                construction::status(l, paused, demo)
            };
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
