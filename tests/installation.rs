//! Opt-in, read-only tests for the German Gold installation described in
//! docs/ARCHAEOLOGY.md. Run in release mode. No window server required.
use settlers2_rs::assets::{Graphics, Map};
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
