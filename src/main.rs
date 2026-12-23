#![forbid(unsafe_code)]
mod construction;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use settlers2_rs::assets::{FlagSprites, Graphics, Map};
use settlers2_rs::render::{Camera, Renderer, HEIGHT, WIDTH};
use settlers2_rs::sim::{replay::Replay, Pacer};
use settlers2_rs::world::{Direction, Layer, Node, Queries, WorldRules};
use std::env;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
    let mut map_file = PathBuf::from("DATA/MAPS/MISS200.WLD");
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--roads") => roads = true,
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
                println!("settlers2-rs [--data DIR] [--map FILE] [--inspect X Y | --roads]\n\
                DIR defaults to S2_DATA or ~/Games/siedler2. FILE is absolute or relative to DIR.\n\
                --inspect prints a wrapped node and local site checks without opening a window.\n\
                --roads assigns unclaimed land to player 0 in memory for construction tests.\n\
                F place/finish, R land, V water, 1..6 move/extend E SE SW W NW NE.\n\
                Backspace undo, X cancel, Delete remove, T walk or G ware between two flags.\n\
                Pan with arrow keys, WASD or left drag. Home returns to the start. F3 toggles diagnostics. Escape exits.");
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
    let path = root.join(map_file);
    let mut map = Map::load(&path)?;
    let sprites = if roads {
        if inspect.is_some() {
            return Err("use --inspect or --roads separately".into());
        }
        map.world = map.world.with_fixture_owner(0).unwrap();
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
    let home = Camera::at(world, start);
    let mut camera = home;
    let mut scene = Renderer::new(world, &gfx);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let title = format!(
        "Settlers2-RS  |  M003  |  {name}  |  {} x {}",
        world.width(),
        world.height()
    );
    let mut window = Window::new(&title, WIDTH, HEIGHT, WindowOptions::default())?;
    window.set_target_fps(60);
    let mut replay = Replay::new(Queries::new(world, gfx.rules()), 1234);
    let mut controls = construction::Controls::default();
    if roads {
        window.set_title(&format!(
            "{title}  |  Roads fixture  |  F flag, R land, V water, 1-6 direction"
        ));
    }
    let mut pacer = Pacer::default();
    let mut overlay = true;
    let mut last_mouse = None;
    let mut pan_fraction = 0u128;
    let started = Instant::now();
    let mut last = started;
    let mut fps_start = started;
    let (mut frames, mut fps) = (0u32, 0u32);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let elapsed = now - last;
        last = now;
        for _ in 0..pacer.advance(elapsed) {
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
        if window.get_mouse_down(MouseButton::Left) {
            if let (Some((ax, ay)), Some((bx, by))) = (last_mouse, mouse) {
                camera.pan(world, ax - bx, ay - by);
            }
            last_mouse = mouse;
        } else {
            last_mouse = None;
        }
        if window.is_key_pressed(Key::Home, KeyRepeat::No) {
            camera = home;
        }
        if window.is_key_pressed(Key::F3, KeyRepeat::No) {
            overlay = !overlay;
        }
        if roads {
            controls.input(&window);
        }

        if now - fps_start >= Duration::from_secs(1) {
            fps = (f64::from(frames) / (now - fps_start).as_secs_f64()).round() as u32;
            frames = 0;
            fps_start = now;
        }
        // Two presentation-only color cycles, one step per nine nominal IRQs.
        let cycle = ((now - started).as_millis() / 150) as usize;
        let sim = replay.simulation();
        let frame = if let Some(sprites) = &sprites {
            scene.draw_roads(camera, sim.animation(), cycle, replay.network(), sprites)
        } else {
            scene.draw(camera, sim.animation(), cycle)
        };
        let output = if overlay {
            scene.present(camera, sim.ticks(), fps)
        } else {
            frame
        };
        window.update_with_buffer(output, WIDTH, HEIGHT)?;
        frames += 1;
    }
    let center = camera.center_node(world);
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
