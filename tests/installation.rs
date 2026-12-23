//! Opt-in, read-only tests for the German Gold installation described in
//! docs/ARCHAEOLOGY.md. Run in release mode. No window server required.
use settlers2_rs::assets::{FlagSprites, Graphics, Map};
use settlers2_rs::render::{Camera, Renderer, HEIGHT, WIDTH};
use settlers2_rs::sim::replay::{Command, Replay, Stamp};
use settlers2_rs::world::{Direction, Layer, Node, Queries, World, WorldRules};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("S2_DATA")
        .expect("set S2_DATA to the installation root")
        .into()
}

fn maps(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for folder in ["MAPS", "MAPS2", "MAPS3", "MAPS4"] {
        files.extend(
            std::fs::read_dir(dir.join("DATA").join(folder))
                .unwrap()
                .map(|r| r.unwrap().path())
                .filter(|p| p.extension().is_some_and(|s| s == "WLD")),
        );
    }
    files.sort();
    files
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_maps_and_terrain_pages() {
    let dir = root();
    let sets = [0, 1, 2].map(|n| Graphics::load(&dir, n).unwrap());
    for set in 0..=2 {
        FlagSprites::load(&dir, set).unwrap();
    }
    let mut rendered = [0; 3];
    let mut mismatches = 0;
    let mut rejected = Vec::new();
    for path in maps(&dir) {
        let map = match Map::load(&path) {
            Ok(map) => map,
            Err(err) if path.ends_with("MAPS3/AKARTE08.WLD") => {
                assert!(err.to_string().contains("expected object 10001, found 0"));
                rejected.push(path);
                continue;
            }
            Err(err) => panic!("{err}"),
        };
        let w = &map.world;
        if map.header_size != (w.width() as u16, w.height() as u16) {
            mismatches += 1;
        }
        assert!(w.plane(Layer::Scratch).iter().all(|&b| b == 0));
        let set = usize::from(map.set);
        let mut view = Renderer::new(w, &sets[set]);
        let camera = Camera::at(w, map.start.unwrap_or_default());
        let frame = view.draw(camera, 0, 0);
        assert_eq!(frame.len(), WIDTH * HEIGHT);
        assert!(
            frame.iter().any(|&p| p != frame[0]),
            "blank frame for {}",
            path.display()
        );
        rendered[set] += 1;
    }
    println!(
        "rendered per set {rendered:?}, differing size hints {mismatches}, rejected {rejected:?}"
    );
    assert_eq!(rendered, [35, 7, 6]);
    assert_eq!((mismatches, rejected.len()), (7, 1));
}

#[test]
#[ignore = "requires German Gold game files"]
fn redo_and_wrap_reproduce_scene_without_advancing_gameplay() {
    let root = root();
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let w = &map.world;
    let gfx = Graphics::load(&root, map.set).unwrap();
    let mut scene = Renderer::new(w, &gfx);
    let home = Node { x: 33, y: 38 };
    assert_eq!(map.start, Some(home));
    let mut camera = Camera::at(w, home);
    let rules = WorldRules::load(&root).unwrap();
    let queries = Queries::new(w, &rules);
    let mut sim = Replay::new(queries, 1234);
    let mut twin = Replay::new(queries, 1234);
    for tick in 1..=8 {
        for (sequence, cmd) in [(1, Command::DrawForTest), (0, Command::Site(home))] {
            for run in [&mut sim, &mut twin] {
                run.schedule(Stamp { tick, sequence }, cmd).unwrap();
            }
        }
    }
    let first = scene.draw(camera, 0, 0).to_vec();
    let trees = scene.draw(camera, 1, 0);
    assert!(
        trees != first.as_slice(),
        "expected a tree animation change"
    );
    assert!(
        scene.draw(camera, 0, 1) != first.as_slice(),
        "expected a palette change"
    );
    for i in 0..8 {
        assert_eq!(sim.step(), twin.step());
        camera.pan(w, 448, 224);
        let frame = scene.draw(camera, sim.simulation().animation(), i + 1);
        if i == 0 {
            assert!(frame != first.as_slice());
        }
    }
    assert_eq!(camera.center_node(w), home);
    assert_eq!(sim.checkpoint(), twin.checkpoint());
    assert!(scene.draw(camera, sim.simulation().animation(), 8) == first);
}

#[test]
#[ignore = "requires German Gold game files"]
fn scrolling_matches_full_redraw_at_each_seam() {
    for (set, file) in ["MAPS/MISS200.WLD", "MAPS/MISS204.WLD", "MAPS4/KARTE02.WLD"]
        .iter()
        .enumerate()
    {
        let map = Map::load(&root().join("DATA").join(file)).unwrap();
        assert_eq!(map.set as usize, set);
        let gfx = Graphics::load(&root(), map.set).unwrap();
        let w = &map.world;
        let mut scene = Renderer::new(w, &gfx);
        let mut camera = Camera::at(w, Node::default());
        scene.draw(camera, 0, 0);
        // FNV-1a over numeric RGB words in row-major order, without the HUD.
        let mut signature = 0xcbf29ce484222325u64;
        for (i, (dx, dy)) in [
            (-35, -16),
            (7, 12),
            (1, -1),
            (0, 100),
            (-360, 0),
            (448, 224),
            (-312, -401),
            (1024, 0),
            (3, -20),
        ]
        .into_iter()
        .enumerate()
        {
            camera.pan(w, dx, dy);
            let mut reference = Renderer::new(w, &gfx);
            let phase = (i % 8) as u8;
            let a = scene.draw(camera, phase, i);
            let b = reference.draw(camera, phase, i);
            let diff = a.iter().zip(b).filter(|(x, y)| x != y).count();
            assert_eq!(diff, 0, "{file} scroll by {dx}, {dy}");
            for pixel in a {
                signature = (signature ^ u64::from(*pixel)).wrapping_mul(0x100000001b3);
            }
        }
        // From M001 running the same camera and phase sequence.
        let expected = [0x98bd13415a842695, 0x1204add51403c1e1, 0xe3da51af61d3829f];
        assert_eq!(signature, expected[set], "{file} pixel regression");
        println!("{file} {signature:016x}");
    }
}

fn site_differences(w: &World, rules: &WorldRules) -> usize {
    let q = Queries::new(w, rules);
    let mut differences = 0;
    for y in 0..w.height() {
        for x in 0..w.width() {
            let node = Node { x, y };
            if q.site(node).encoded() != w.get(Layer::Sites, node) {
                differences += 1;
            }
        }
    }
    differences
}

#[test]
#[ignore = "requires German Gold game files"]
fn compare_stored_lighting_and_site_bytes() {
    let dir = root();
    let rules = WorldRules::load(&dir).unwrap();
    let mut counts = (0, 0, 0);
    for path in maps(&dir) {
        if path.ends_with("MAPS3/AKARTE08.WLD") {
            continue;
        }
        let w = Map::load(&path).unwrap().world;
        assert_eq!(light_differences(&w), 0, "{} lighting", path.display());
        let different = site_differences(&w, &rules);
        if path.ends_with("MAPS3/AKARTE02.WLD") {
            // In SetSite the center border check is absent from the editor build.
            // Toggle just this input in a private byte buffer and check the whole plane.
            assert_eq!(different, 9);
            let mut bytes = std::fs::read(&path).unwrap();
            let area = w.plane(Layer::Right).len();
            let start = 2368 + 2 * (16 + area);
            let right = &mut bytes[start..start + area];
            assert_eq!(right, w.plane(Layer::Right));
            assert_eq!(right.iter().filter(|v| **v & 128 != 0).count(), 10);
            let q = Queries::new(&w, &rules);
            let mut border_differences = 0;
            for (i, tex) in right.iter_mut().enumerate() {
                if *tex & 0x80 == 0 {
                    continue;
                }
                let n = Node {
                    x: i as i32 % w.width(),
                    y: i as i32 / w.width(),
                };
                let stored = w.get(Layer::Sites, n);
                let computed = q.site(n).encoded();
                if stored != computed {
                    assert_eq!((stored, computed), (0x09, 0x68));
                    border_differences += 1;
                }
                *tex &= 0x7f;
            }
            assert_eq!(border_differences, different);
            let control = Map::decode(&bytes).unwrap();
            assert_eq!(site_differences(&control.world, &rules), 0);
        } else {
            assert_eq!(different, 0, "{}", path.display());
        }
        counts.0 += 1;
        counts.1 += w.plane(Layer::Sites).len();
        counts.2 += different;
    }
    println!("maps, sites, differences {counts:?}");
    assert_eq!(counts, (48, 921600, 9));
}

// Diagnostic only. Gold's LightAt revisits the center instead of moving east.
// Combine its six slopes algebraically. Do not change the renderer or the file.
fn light_differences(w: &World) -> usize {
    use Direction::*;
    let h = |n| i32::from(w.elevation(n));
    let mut differences = 0;
    for y in 0..w.height() {
        for x in 0..w.width() {
            let n = Node { x, y };
            let west = w.neighbour(n, West);
            let slope = 2 * h(west)
                + h(w.neighbour(west, West))
                + 3 * (h(w.neighbour(west, SouthWest)) - h(w.neighbour(n, NorthEast)) - h(n));
            let expected = (64 - 3 * slope).clamp(0, 128) as u8;
            differences += usize::from(w.get(Layer::Light, n) != expected);
        }
    }
    differences
}

#[test]
#[ignore = "requires German Gold game files"]
fn shifted_map_compares_both_alignment_hypotheses_in_memory() {
    let dir = root();
    let rules = WorldRules::load(&dir).unwrap();
    let control = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    assert_eq!(light_differences(&control.world), 0);
    let mut bytes = std::fs::read(dir.join("DATA/MAPS3/AKARTE08.WLD")).unwrap();
    assert!(Map::decode(&bytes).is_err());
    assert_eq!(&bytes[2342..2346], &[0, 0, 0x11, 0x27]);
    bytes.drain(2342..2344);
    let start = 2368;
    let end = start + 128 * 144 - 2;
    assert_eq!(&bytes[end..end + 2], &[0x10, 0x27]);
    let last = bytes[end - 1];
    let mut tail = bytes.clone();
    tail.splice(end..end, [last; 2]);
    bytes.splice(start..start, [0; 2]);
    let compare = |data: &[u8]| {
        let w = Map::decode(data).unwrap().world;
        (light_differences(&w), site_differences(&w, &rules))
    };
    let a = compare(&tail);
    let b = compare(&bytes);
    println!("shifted map (light, site) differences tail={a:?}, front={b:?}");
    assert_eq!(a, (7056, 919));
    assert_eq!(b, (0, 0));
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_road_preview_split_and_redraw() {
    use settlers2_rs::roads::{Change, Edit::*, Kind, Mode, Network};
    let root = root();
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let sprites = FlagSprites::load(&root, map.set).unwrap();
    let home = map.start.unwrap();
    assert_eq!(map.world.owner(home), None);
    let w = map.world.with_fixture_owner(0).unwrap();
    let mut scene = Renderer::new(&w, &gfx);
    let mut net = Network::new(&w, gfx.rules());
    let camera = Camera::at(&w, home);
    let first = scene.draw(camera, 0, 0).to_vec();
    assert!(scene.draw_roads(camera, 0, 0, &net, &sprites) == first);
    let Change::Placed(a) = net.apply(0, Place(home)).unwrap() else {
        panic!()
    };
    let flag = scene.draw_roads(camera, 0, 0, &net, &sprites).to_vec();
    assert_nearby_changes(&first, &flag, 32);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    net.apply(0, Step(Direction::East)).unwrap();
    let preview = scene.draw_roads(camera, 0, 0, &net, &sprites);
    assert_nearby_changes(&flag, preview, 65);
    net.apply(0, Cancel).unwrap();
    assert!(scene.draw_roads(camera, 0, 0, &net, &sprites) == flag);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    for _ in 0..4 {
        net.apply(0, Step(Direction::East)).unwrap();
    }
    let Change::Built { to: b, .. } = net.apply(0, Finish).unwrap() else {
        panic!()
    };
    let Change::Placed(c) = net.apply(0, Place(Node { x: 35, y: 38 })).unwrap() else {
        panic!()
    };
    let path = net.route(a, b, Mode::Walk).unwrap().route.unwrap();
    assert_eq!(path.flags, [a, c, b]);
    assert_eq!(path.cost, 4);
    assert_eq!(net.route(b, a, Mode::Ware).unwrap().route.unwrap().cost, 24);
    let mut view = camera;
    let mut signature = 0xcbf29ce484222325u64;
    for (phase, (dx, dy)) in [(0, 0), (0, 0), (509, 6), (215, 371), (-724, -377)]
        .into_iter()
        .enumerate()
    {
        view.pan(&w, dx, dy);
        let mut fresh = Renderer::new(&w, &gfx);
        let frame = scene.draw_roads(view, phase as u8, phase, &net, &sprites);
        assert!(frame == fresh.draw_roads(view, phase as u8, phase, &net, &sprites));
        for &pixel in frame {
            signature = (signature ^ u64::from(pixel)).wrapping_mul(0x100000001b3);
        }
    }
    println!("MISS200 roads {signature:016x}");
    assert_eq!(signature, 0x817029382b86a847);
    net.apply(0, RemoveRoad(path.roads[0])).unwrap();
    assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
    for id in [c, a, b] {
        net.apply(0, RemoveFlag(id)).unwrap();
    }
    assert!(scene.draw_roads(camera, 0, 0, &net, &sprites) == first);
}

fn assert_nearby_changes(a: &[u32], b: &[u32], distance: usize) {
    let mut count = 0;
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        if x != y {
            assert!((i % WIDTH).abs_diff(WIDTH / 2) <= distance);
            assert!((i / WIDTH).abs_diff(HEIGHT / 2) <= 64);
            count += 1;
        }
    }
    assert!(count > 20);
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_coasts_four_step_waterways_across_all_three_sets() {
    use settlers2_rs::roads::{Change, Edit::*, Kind, Mode, Network};
    use Direction::*;
    let root = root();
    let mut signatures = Vec::new();
    for (file, x, y, direction) in [
        ("MAPS/MISS200.WLD", 19, 10, SouthEast),
        ("MAPS/MISS204.WLD", 119, 4, SouthWest),
        ("MAPS4/KARTE02.WLD", 53, 3, East),
    ] {
        let map = Map::load(&root.join("DATA").join(file)).unwrap();
        let gfx = Graphics::load(&root, map.set).unwrap();
        let sprites = FlagSprites::load(&root, map.set).unwrap();
        let w = map.world.with_fixture_owner(0).unwrap();
        let start = Node { x, y };
        let mut net = Network::new(&w, gfx.rules());
        let Change::Placed(a) = net.apply(0, Place(start)).unwrap() else {
            panic!()
        };
        net.apply(0, Begin(a, Kind::Water)).unwrap();
        for _ in 0..4 {
            net.apply(0, Step(direction)).unwrap();
        }
        let Change::Built { to: b, .. } = net.apply(0, Finish).unwrap() else {
            panic!()
        };
        for id in [a, b] {
            assert!(net.flag(id).unwrap().flag.landing);
        }
        assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
        assert_eq!(net.route(a, b, Mode::Ware).unwrap().route.unwrap().cost, 14);
        let mut scene = Renderer::new(&w, &gfx);
        let camera = Camera::at(&w, start);
        let frame = scene.draw_roads(camera, 3, 2, &net, &sprites);
        let signature = frame.iter().fold(0xcbf29ce484222325u64, |acc, &p| {
            (acc ^ u64::from(p)).wrapping_mul(0x100000001b3)
        });
        println!("{file} water {signature:016x}");
        signatures.push(signature);
    }
    assert_eq!(
        signatures,
        [0x69440721d41237a2, 0x1bb6a8a7ca29a005, 0x06c3967fde0ffa0a]
    );
}
