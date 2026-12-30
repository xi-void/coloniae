//! Opt-in, read-only tests for the verified Gold installations described in
//! docs/ARCHAEOLOGY.md. Run in release mode. No window server required.
use coloniae::assets::{FlagSprites, Graphics, Map};
use coloniae::render::{Camera, Renderer, HEIGHT, WIDTH};
use coloniae::sim::replay::{Command, Replay, Stamp};
use coloniae::world::{Direction, Layer, Node, Queries, World, WorldRules};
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
#[ignore = "requires German Gold or English GOG game files"]
fn installed_maps_and_terrain_pages() {
    use coloniae::assets::{Edition, Mission};
    let dir = root();
    let edition = Edition::detect(&dir).unwrap();
    // Exercise every regional mission block, including the world table in
    // the executable. No sibling installation is involved in this check.
    for chapter in 1..=10 {
        let mission = Mission::load(&dir, chapter).unwrap();
        assert!(dir.join(mission.path()).is_file());
    }
    for chapter in 1..=9 {
        let mission = Mission::world(&dir, chapter).unwrap();
        assert!(dir.join(mission.path()).is_file());
    }
    let sets = [0, 1, 2].map(|n| Graphics::load(&dir, n).unwrap());
    for set in 0..=2 {
        let flags = FlagSprites::load(&dir, set).unwrap();
        coloniae::assets::Workers::load(&dir, &sets[usize::from(set)], &flags).unwrap();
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
    assert_eq!(mismatches, 7);
    match edition {
        Edition::German => {
            assert_eq!(rendered, [35, 7, 6]);
            assert_eq!(rejected.len(), 1);
        }
        Edition::English => {
            // OMAP08 has a valid WORLD record. Its German counterpart
            // AKARTE08 still fails the original shifted-map guard.
            assert_eq!(rendered, [36, 7, 6]);
            assert!(rejected.is_empty());
        }
    }
}

#[test]
#[ignore = "requires German Gold and the Cozy granite sheets"]
fn visual_granite_coverage_counts_only_active_pictures_and_shadows() {
    use coloniae::{
        assets::{VisualProfile, Visuals},
        render::Coverage,
    };
    use std::fs;

    let root = root();
    let map = Map::load(&root.join("DATA/MAPS4/KARTE12.WLD")).unwrap();
    let report = |pack: &Visuals| {
        let gfx = Graphics::load(&root, map.set).unwrap().with_visuals(pack);
        let mut scene = Renderer::new(&map.world, &gfx);
        scene.set_coverage(Coverage::Granite, None, None, None);
        let mut csv = Vec::new();
        scene.write_coverage(&mut csv).unwrap();
        String::from_utf8(csv).unwrap()
    };
    let full = Visuals::load(VisualProfile::Cozy, std::path::Path::new("visuals/cozy")).unwrap();
    let csv = report(&full);
    let granite = |line: &&str| line.starts_with("resource,0,Granite,");
    assert_eq!(csv.lines().filter(granite).count(), 48);
    assert!(csv
        .lines()
        .filter(granite)
        .all(|s| s.contains(",Independent,,")));
    let dir = std::env::temp_dir().join(format!("coloniae-granite-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::copy("visuals/cozy/granite/spire.png", dir.join("spire.png")).unwrap();
    // Omit CC altogether and request the installed shadow under CD.
    fs::write(
        dir.join("profile.toml"),
        r#"schema = 1
id = "cozy"
[[resource]]
id = "greenland.granite.spire"
image = "spire.png"
anchor = [42, 67]
density = 2
frames = 6
variants = 4
"#,
    )
    .unwrap();
    let partial = Visuals::load(VisualProfile::Cozy, &dir);
    fs::remove_dir_all(dir).unwrap();
    let csv = report(&partial.unwrap());
    assert_eq!(csv.lines().filter(granite).count(), 24 + 6 + 12);
    for frame in 0..6 {
        for prefix in ["single", "spire"] {
            assert!(csv.contains(&format!(
                "Granite,granite.{prefix}.f{frame}.shadow,MAP_0_Z.LST,Gold,"
            )));
        }
        assert!(csv.contains(&format!(
            "Granite,granite.single.f{frame},MAP_0_Z.LST,Gold,"
        )));
        assert!(!csv.contains(&format!("Granite,granite.spire.f{frame},")));
    }
}

#[test]
#[ignore = "requires German Gold and the Cozy oak sheet"]
fn visual_tree_only_pack_invalidates_paused_frames_and_names_fallbacks() {
    use coloniae::{
        assets::{InterfaceArt, Language, VisualProfile, Visuals, Workers},
        logistics::{GoldStart, Stock},
        render::{Coverage, Interface, Resolution},
    };
    use std::{fs, time::Duration};

    // Even completely dry maps can have a terrain animation buffer. Omit
    // coast and lava from the pack so only the canopy can trigger a repaint.
    let dir = std::env::temp_dir().join(format!("coloniae-oak-only-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::copy(
        "visuals/cozy/vegetation/oak-mature.png",
        dir.join("oak.png"),
    )
    .unwrap();
    fs::write(
        dir.join("profile.toml"),
        r#"schema = 1
id = "cozy"
[[resource]]
id = "greenland.oak.mature"
origin = "independent"
image = "oak.png"
anchor = [33, 70]
density = 2
frames = 8
variants = 2
embedded_shadow = true
"#,
    )
    .unwrap();
    let pack = Visuals::load(VisualProfile::Cozy, &dir);
    fs::remove_dir_all(dir).unwrap();
    let root = root();
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&pack.unwrap());
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let size = Resolution::VGA;
    let ui = Interface::with_resolution(
        InterfaceArt::for_player(&root, &gfx, Language::De, None).unwrap(),
        size,
    );
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let hq = map.start.unwrap();
    let run = Replay::with_hq(&mut map.world, gfx.rules(), hq, stock, 1234).unwrap();
    let camera = Camera::at(run.world(), hq).with_resolution(size);
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    let mut sample = |millis| {
        scene.ambient_time(Duration::from_millis(millis));
        scene
            .draw_live(camera, 0, &run, (&flags, &workers), &ui, || None)
            .to_vec()
    };
    let first = sample(0);
    assert!(first == sample(266));
    assert!(first != sample(267));
    assert!(first == sample(2134));

    scene.set_coverage(Coverage::Vegetation, None, None, None);
    assert_eq!(scene.cycle_coverage_filter(), Coverage::Trees);
    let mut csv = Vec::new();
    scene.write_coverage(&mut csv).unwrap();
    let report = String::from_utf8(csv).unwrap();
    // The 16 independent cells replace eight Gold pictures and eight shadows.
    assert!(report.contains("summary,0,Vegetation,,,,,,320,0"));
    let oak = |line: &&str| line.starts_with("resource,0,Trees,oak.mature.");
    assert_eq!(report.lines().filter(oak).count(), 16);
    assert!(report
        .lines()
        .filter(oak)
        .all(|s| s.contains(",oak.png,Independent,,")));
    for role in [
        "Trees,oak.growing.f2",
        "Trees,oak.falling.f3",
        "Grain,stubble2.f0",
    ] {
        for suffix in ["", ".shadow"] {
            assert!(report.contains(&format!("resource,0,{role}{suffix},MAP_0_Z.LST,Gold,")));
        }
    }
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
                run.schedule(Stamp { tick, sequence }, cmd.clone()).unwrap();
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
    use coloniae::roads::{Change, Edit::*, Kind, Mode, Network};
    let root = root();
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .without_mission_scenery();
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
    use coloniae::roads::{Change, Edit::*, Kind, Mode, Network};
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

#[test]
#[ignore = "requires German Gold game files"]
fn hq_inventory_matches_source_aggregates_and_scaling() {
    use coloniae::logistics::{GoldStart, Stock};
    let all =
        [Stock::Low, Stock::Normal, Stock::High].map(|s| GoldStart::load(&root(), s).unwrap());
    let [low, normal, high] = all.each_ref().map(GoldStart::inventory);
    assert_eq!((normal.helpers(), normal.boards()), (52, 44));
    // Fold all counts by JOB_* / WARE_* ID, including zero-stock types.
    // Expected values were computed independently from the reconstruction.
    let fingerprint = |entries: &[u16]| {
        entries.iter().fold(0xcbf29ce484222325u64, |acc, &x| {
            (acc ^ u64::from(x)).wrapping_mul(0x100000001b3)
        })
    };
    assert_eq!(fingerprint(normal.wares()), 0xf1d8e1d66ee2702d);
    assert_eq!(fingerprint(normal.workers()), 0xe9f84ecd0f303ed5);
    assert_eq!(normal.wares().iter().sum::<u16>(), 270);
    assert_eq!(normal.workers().iter().sum::<u16>(), 168);
    assert_eq!(low.wares().map(|n| 2 * n), *normal.wares());
    assert_eq!(low.workers().map(|n| 2 * n), *normal.workers());
    assert_eq!(normal.wares().map(|n| 2 * n), *high.wares());
    assert_eq!(normal.workers().map(|n| 2 * n), *high.workers());
}

#[test]
#[ignore = "requires German Gold game files"]
fn hq_demo_handoffs_match_replay_and_original_art_fixtures() {
    use coloniae::{
        assets::Workers,
        logistics::{schedule_delivery, Duty, GoldStart, Location, Stock},
    };
    let dir = root();
    let mut m = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut second = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, m.set)
        .unwrap()
        .without_mission_scenery();
    let flags = FlagSprites::load(&dir, m.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&dir, Stock::Normal).unwrap();
    let hq = m.start.unwrap();
    let mut run = Replay::with_hq(&mut m.world, gfx.rules(), hq, stock.clone(), 1234).unwrap();
    let mut twin = Replay::with_hq(&mut second.world, gfx.rules(), hq, stock, 1234).unwrap();
    let target = schedule_delivery(&mut run).unwrap();
    assert_eq!(schedule_delivery(&mut twin).unwrap(), target);
    assert_eq!(target, Node { x: 35, y: 43 });
    let world = run.world();
    let entrance = Node { x: 33, y: 39 };
    let camera = Camera::at(world, entrance);
    let mut scene = Renderer::new(world, &gfx);
    let mut hands = Vec::new();
    let mut stops = Vec::new();
    let mut goods = None;
    for t in 0..=253 {
        if t != 0 {
            assert_eq!(run.step(), twin.step());
        }
        let l = run.logistics().unwrap();
        let c = l.counts();
        assert_eq!(c.recruited, u64::from(t >= 15) + u64::from(t >= 47));
        assert_eq!(l.depot().stock.boards(), if t >= 111 { 43 } else { 44 });
        assert_eq!(
            u64::from(l.depot().stock.helpers()) + c.trained + c.recruited,
            52 + c.arrivals
        );
        assert_eq!(
            l.workers()
                .filter(|w| matches!(w.duty, Duty::Serve(_)))
                .count(),
            usize::from(t >= 34) + usize::from(t >= 101)
        );
        if let Some((id, b)) = l.boards().next() {
            assert_eq!(id, *goods.get_or_insert(id));
            assert_eq!(b.owner, 0);
            match b.location {
                Location::Reserved => assert!((96..111).contains(&t)),
                Location::Carried(w) => {
                    let worker = l.workers().find(|f| f.id == w).unwrap();
                    assert_eq!(worker.cargo, Some(id));
                    if hands.last() != Some(&w) {
                        hands.push(w);
                    }
                }
                Location::Flag { flag, slot } => {
                    assert_eq!(l.slots(flag)[slot as usize], Some(id));
                    let node = run.network().flag(flag).unwrap().position;
                    if stops.last().is_none_or(|&(_, p)| p != node) {
                        stops.push((t, node));
                    }
                }
            }
        }
        // Whole-frame checks include the owner stones and flags in M013_BORDERS.md.
        let expected = match t {
            0 => 0xd823289fe4240a38u64,
            20 => 0x34945fce19fbe83b,
            78 => 0x01d57f3a14525f8a,
            120 => 0x76d7ab7f68b1c10f,
            130 => 0x7f8d5c04e7339d33,
            161 => 0xe077ad5809e319e7,
            187 => 0x3e4a3d7fa6da01e4,
            218 => 0x135f9611895133b6,
            253 => 0xb9f0d7000914146c,
            _ => continue,
        };
        let mut shifted = camera;
        shifted.pan(world, 17, -43);
        scene.draw_settlement(shifted, 1, &run, &flags, &workers);
        let frame = scene.draw_settlement(camera, 0, &run, &flags, &workers);
        let mut fresh = Renderer::new(world, &gfx);
        assert!(
            frame == fresh.draw_settlement(camera, 0, &run, &flags, &workers),
            "fresh vs cached tick {t}"
        );
        let hash = frame.iter().fold(0xcbf29ce484222325u64, |acc, &x| {
            (acc ^ u64::from(x)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(hash, expected, "tick {t}");
        assert_eq!(run.checkpoint(), twin.checkpoint());
    }
    assert_eq!(hands.len(), 3);
    assert_ne!(hands[0], hands[2]);
    assert_eq!(
        stops,
        [(130, entrance), (187, Node { x: 34, y: 41 }), (253, target)]
    );
    let l = run.logistics().unwrap();
    let c = l.counts();
    assert_eq!(
        (c.dispatched, c.pickups, c.handoffs, c.delivered),
        (1, 2, 1, 1)
    );
    assert_eq!(
        (c.trained, c.arrivals, l.depot().stock.helpers()),
        (6, 1, 45)
    );
    assert_eq!(l.board(goods.unwrap()).unwrap().delivered, Some(253));
}

#[test]
#[ignore = "requires German Gold game files"]
fn timber_from_a_real_tree_reaches_hq_with_or_without_rendering() {
    use coloniae::{
        assets::Workers,
        logistics::{schedule_timber, GoldStart, Job, Material, Stock},
        sim::replay::Outcome,
    };
    let root = root();
    let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut other = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, m.set)
        .unwrap()
        .without_mission_scenery();
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run = Replay::with_hq(
        &mut m.world,
        gfx.rules(),
        m.start.unwrap(),
        stock.clone(),
        1234,
    )
    .unwrap();
    let mut twin = Replay::with_hq(
        &mut other.world,
        gfx.rules(),
        other.start.unwrap(),
        stock,
        1234,
    )
    .unwrap();
    schedule_timber(&mut run).unwrap();
    schedule_timber(&mut twin).unwrap();
    let world = run.world();
    let camera = Camera::at(world, Node { x: 33, y: 39 });
    let mut scene = Renderer::new(world, &gfx);
    let mut stationary = Renderer::new(world, &gfx);
    let tree = Node { x: 29, y: 41 };
    let mut steps = Vec::new();
    let mut progress = Vec::new();
    let mut chain = Vec::new();
    let mut board = None;
    // Keep the earlier native sample times and also check the new
    // leveling, construction, sawing and first return ticks. The gate
    // order changes both worker positions and which log returns first.
    let frames = [
        (21, 0x95b714e8f9a31184u64),
        (480, 0xb27bed218231a68eu64),
        (691, 0x33ce3a40025eb192u64),
        (810, 0x02287585c27e66e2u64),
        (1053, 0x4a76ba902da946f9u64),
        (1149, 0xe6211a48bfa601dbu64),
        (1338, 0xd16bf1ea01a8d312u64),
        (1430, 0xd67893001030a872u64),
        (1435, 0x6169a5c9dcf4ad8au64),
        (1700, 0x6e114d0430235978u64),
        (2204, 0x1ae54da217cddb4au64),
        (2637, 0x80db94e310ffabcfu64),
        (2685, 0x0b5408f02d26221cu64),
        (2900, 0x04f0b371054da741u64),
        (3117, 0x87f668eaea510c64u64),
        (3165, 0xc9136db1da184f0cu64),
        (3213, 0x40944d24372c7c1bu64),
        (3261, 0xcd9dfadd2b24154du64),
        (3357, 0x07ce4818c84e4710u64),
        (3360, 0x5eb335006b1c7801u64),
        (3499, 0xc2c28bbe82bcbb9bu64),
        (3501, 0xac212acc85637616u64),
        (3513, 0xf7748755a5acb960u64),
    ];
    for t in 1..=3513 {
        let applied = run.step();
        assert_eq!(applied, twin.step());
        for c in applied {
            assert!(
                matches!(c.outcome, Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))),
                "{c:?}"
            );
        }
        let l = run.logistics().unwrap();
        let stats = l.economy();
        let object = run.network().queries().object(tree);
        if object & 0xfc00 == 0xc400 && object & 8 != 0 {
            let stage = (object >> 4) & 3;
            if steps.last() != Some(&stage) {
                steps.push(stage);
            }
        }
        let state = (
            stats.leveled,
            stats.built,
            stats.felled.min(1),
            stats.fresh_sawn,
            stats.fresh_stored,
        );
        if progress.last().is_none_or(|&(_, s)| s != state) {
            progress.push((t, state));
        }
        for worker in l.workers() {
            if let Some(id) = worker.cargo {
                let w = l.ware(id).unwrap();
                if w.tree == Some(tree) {
                    let hop = (worker.job, w.material);
                    if chain.last() != Some(&hop) {
                        chain.push(hop);
                    }
                    if w.material == Material::Board {
                        assert_eq!(id, *board.get_or_insert(id));
                    }
                }
            }
        }
        if let Some(&(_, expected)) = frames.iter().find(|&&(n, _)| n == t) {
            let mut pan = camera;
            pan.pan(world, 33, -17);
            // Leveling changes both face bounds and neighboring light.
            // Exercise the first draw after the edit, before scrolling back.
            let mut fresh_pan = Renderer::new(world, &gfx);
            assert!(
                scene.draw_settlement(pan, 5, &run, &flags, &art)
                    == fresh_pan.draw_settlement(pan, 5, &run, &flags, &art),
                "stale moving view {t}"
            );
            let pixels = scene.draw_settlement(camera, 0, &run, &flags, &art);
            let mut fresh = Renderer::new(world, &gfx);
            assert!(
                pixels == fresh.draw_settlement(camera, 0, &run, &flags, &art),
                "stale redraw {t}"
            );
            assert!(
                stationary.draw_settlement(camera, 0, &run, &flags, &art) == pixels,
                "stale stationary view {t}"
            );
            let actual = pixels.iter().fold(0xcbf29ce484222325u64, |acc, &p| {
                (acc ^ u64::from(p)).wrapping_mul(0x100000001b3)
            });
            assert_eq!(actual, expected, "frame {t}");
            assert_eq!(run.checkpoint(), twin.checkpoint());
        }
    }
    assert_eq!(steps, [0, 1, 2, 3]);
    assert_eq!(
        progress.iter().map(|(t, _)| *t).collect::<Vec<_>>(),
        [1, 691, 1053, 1338, 2685, 3165, 3501, 3513]
    );
    assert_eq!(
        chain,
        [
            (Job::Woodcutter, Material::Log),
            (Job::Helper, Material::Log),
            (Job::Carpenter, Material::Board),
            (Job::Helper, Material::Board)
        ]
    );
    let l = run.logistics().unwrap();
    let e = l.economy();
    assert_eq!(e.first_return, Some((3513, tree, board.unwrap())));
    assert_eq!(
        (e.boards_used, e.stones_used, e.felled, e.logs_used),
        (4, 2, 3, 2)
    );
    assert_eq!(&l.depot().stock.wares()[..3], &[19, 41, 66]);
    assert_eq!(l.depot().stock.workers()[19..21], [10, 6]);
    assert!(l.buildings().all(|b| b.staffed()));
}

fn pixel_hash(frame: &[u32]) -> u64 {
    frame.iter().fold(0xcbf29ce484222325u64, |acc, &v| {
        (acc ^ u64::from(v)).wrapping_mul(0x100000001b3)
    })
}

#[test]
#[ignore = "requires German Gold game files"]
fn mission_lists_match_scripts_and_recover_static_scenery() {
    use coloniae::assets::{Decoration, InterfaceArt};
    let dir = root();
    let sets = [0, 1, 2].map(|i| {
        let gfx = Graphics::load(&dir, i).unwrap();
        InterfaceArt::load(&dir, &gfx).unwrap();
        gfx
    });
    let mut totals = [0; 5];
    let mut affected = 0;
    for file in maps(&dir) {
        if file.ends_with("MAPS3/AKARTE08.WLD") {
            continue;
        }
        let m = Map::load(&file).unwrap();
        let gfx = &sets[usize::from(m.set)];
        let campaign = file
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .strip_prefix("MISS20")
            .map(|index| {
                let script =
                    std::fs::read(dir.join(format!("DATA/MISSIONS/MIS_000{index}.RTX"))).unwrap();
                let text = String::from_utf8_lossy(&script);
                let value = |key| {
                    text.lines()
                        .find_map(|line| {
                            let mut words = line.split_ascii_whitespace();
                            (words.next() == Some(key))
                                .then(|| words.next().unwrap().parse::<usize>().unwrap())
                        })
                        .unwrap()
                };
                assert_eq!(
                    value("!GLOBAL_SET_MAP"),
                    200 + index.parse::<usize>().unwrap()
                );
                value("!GLOBAL_SET_BOBS")
            });
        let mut found = false;
        for (&lo, &hi) in m
            .world
            .plane(Layer::ObjectLow)
            .iter()
            .zip(m.world.plane(Layer::ObjectHigh))
        {
            let id = u16::from_le_bytes([lo, hi]);
            if id & 0xfc00 != 0xc800 {
                continue;
            }
            let decor = gfx.decoration(id).unwrap();
            if let Some(list) = decor.mission {
                if let Some(expected) = campaign {
                    assert_eq!(usize::from(list), expected, "{file:?}");
                }
                found = true;
                totals[usize::from(list)] += 1;
            }
        }
        affected += usize::from(found);
    }
    assert_eq!((affected, totals), (12, [22, 2059, 5, 1, 0]));
    let g = &sets[0];
    assert_eq!(
        g.decoration(0xc815),
        Some(Decoration {
            mission: Some(0),
            image: 0,
            shadow: 1
        })
    );
    assert_eq!(
        g.decoration(0xc80b),
        Some(Decoration {
            mission: None,
            image: 511,
            shadow: 611
        })
    );
    assert_eq!(
        g.decoration(0xc832),
        Some(Decoration {
            mission: Some(4),
            image: 0,
            shadow: 1
        })
    );
    assert!(g.decoration(0xc833).is_none());
    assert!(g.decoration(0xc415).is_none());
}

#[test]
#[ignore = "requires German Gold game files"]
fn miss200_wreck_uses_original_hotspots_shadow_and_clipping() {
    let dir = root();
    let m = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let w = &m.world;
    let n = Node { x: 32, y: 51 };
    assert_eq!(
        (w.get(Layer::ObjectLow, n), w.get(Layer::ObjectHigh, n)),
        (21, 200)
    );
    assert_eq!(w.elevation(n), 0);
    assert_eq!(w.object(Node { x: 34, y: 49 }), 0);
    let g = Graphics::load(&dir, m.set).unwrap();
    let base = Graphics::load(&dir, m.set)
        .unwrap()
        .without_mission_scenery();
    let mut scene = Renderer::new(w, &g);
    let mut before = Renderer::new(w, &base);
    let mut checks = vec![];
    for (x, y) in [
        (512, 384),
        (0, 384),
        (1023, 384),
        (512, 16),
        (512, 767),
        (512, 384),
    ] {
        let mut c = Camera::at(w, n);
        c.pan(w, 512 - x, 384 - y);
        let frame = scene.draw(c, 0, 0);
        let old = before.draw(c, 0, 0);
        let mut count = 0;
        for (i, (a, b)) in frame.iter().zip(old).enumerate() {
            if a != b {
                count += 1;
                let dx = (i % WIDTH) as i32 - x;
                let dy = (i / WIDTH) as i32 - y;
                assert!((-46..29).contains(&dx) && (-49..2).contains(&dy));
            }
        }
        assert!(count > 0);
        assert!(frame == Renderer::new(w, &g).draw(c, 0, 0));
        checks.push((count, pixel_hash(frame)));
    }
    println!("wreck frames {checks:x?}");
    assert_eq!(checks[0], checks[5]);
    assert_eq!(
        &checks[..5],
        &[
            (1449, 0xd8f539605b79844b),
            (376, 0xe7e88fabf2746b60),
            (1103, 0xaa4b49e06bc2e63e),
            (904, 0xe62a4af7c3652a24),
            (1440, 0x966ff99ed4496f9a)
        ]
    );
}

#[test]
#[ignore = "requires German Gold game files"]
fn native_desktop_aid_pages_and_drag_are_presentation_only() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, Stock},
        render::Interface,
    };
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &g).unwrap());
    let run = Replay::with_hq(
        &mut map.world,
        g.rules(),
        map.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let state = run.checkpoint();
    let w = run.world();
    let home = Camera::at(w, Node { x: 33, y: 39 });
    let mut c = home;
    let mut scene = Renderer::new(w, &g);
    let mut hashes = vec![];
    let draw = |scene: &mut Renderer<'_>, c, ui: &Interface| {
        let frame = scene.draw_play(c, 3, &run, &flags, &workers, ui);
        assert!(frame == Renderer::new(w, &g).draw_play(c, 3, &run, &flags, &workers, ui));
        pixel_hash(frame)
    };
    let click = |ui: &mut Interface, c: &mut Camera, p| {
        for left in [true, true, false] {
            assert!(ui.input(&run, c, &flags, Some(p), left, false).is_none());
        }
    };
    assert!(!ui.aid_visible());
    hashes.push(draw(&mut scene, c, &ui));
    click(&mut ui, &mut c, (530, 749));
    assert!(ui.aid_visible());
    ui.input(&run, &mut c, &flags, None, false, false);
    hashes.push(draw(&mut scene, c, &ui));
    assert_ne!(hashes[0], hashes[1]);
    ui.toggle_aid();
    assert_eq!(draw(&mut scene, c, &ui), hashes[0]);
    ui.toggle_aid();
    click(&mut ui, &mut c, (467, 310));
    assert_eq!(ui.selection(), map.start);
    hashes.push(draw(&mut scene, c, &ui));
    click(&mut ui, &mut c, (590, 477));
    hashes.push(draw(&mut scene, c, &ui));
    // A captured EV_LUP clears the book tip. Entering it again must
    // reproduce the original hovered worker page, without changing stock.
    for p in [(490, 477), (590, 477)] {
        assert!(ui
            .input(&run, &mut c, &flags, Some(p), false, false)
            .is_none());
    }
    // Full-frame fingerprints include the corrected M015.5 ornament insets.
    assert_eq!(draw(&mut scene, c, &ui), 0x12b2075bfd7d693c);
    assert_ne!(hashes[2], hashes[3]);
    assert!(ui.dismiss());
    for (p, left, right) in [
        ((128, 128), false, true),
        ((256, 192), true, true),
        ((256, 192), true, false),
        ((256, 192), false, false),
    ] {
        assert!(ui
            .input(&run, &mut c, &flags, Some(p), left, right)
            .is_none());
    }
    assert!(ui.selection().is_none());
    let mut shifted = home;
    shifted.pan(w, 384, 192);
    assert_eq!(c, shifted);
    hashes.push(draw(&mut scene, c, &ui));
    ui.input(&run, &mut c, &flags, None, false, false);
    assert_eq!(draw(&mut scene, home, &ui), hashes[1]);
    assert!(state == run.checkpoint());
    assert_eq!(
        hashes,
        [
            0x7ab2d781a25217f0,
            0xab2fdb2a26f6064e,
            // Both stock pages default to Gold’s illuminated Auslagern control.
            0x11f7ace948949e75,
            0x670dfc767817dfcf,
            0x745cba23d28f2af6
        ]
    );
}

#[test]
#[ignore = "requires German Gold game files"]
fn economy_replays_through_meals_exhaustion_and_tool_return() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{schedule_economy, GoldStart, Material::*, Stage, Stock, ECONOMY_MAP},
        render::Interface,
        sim::replay::Outcome,
    };
    let dir = root();
    let mut m = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let mut copy = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let g = Graphics::load(&dir, m.set).unwrap();
    let flags = FlagSprites::load(&dir, m.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let ui = Interface::new(InterfaceArt::load(&dir, &g).unwrap());
    let start = GoldStart::load(&dir, Stock::Normal).unwrap();
    let mut a = Replay::with_hq(
        &mut m.world,
        g.rules(),
        m.start.unwrap(),
        start.clone(),
        1234,
    )
    .unwrap();
    let mut b =
        Replay::with_hq(&mut copy.world, g.rules(), copy.start.unwrap(), start, 1234).unwrap();
    let initial = *a.logistics().unwrap().depot().stock.wares();
    for run in [&mut a, &mut b] {
        schedule_economy(run).unwrap();
    }
    let w = a.world();
    let mut scene = Renderer::new(w, &g);
    let home = Camera::at(w, Node { x: 13, y: 52 });
    let mut hashes = Vec::new();
    let mut empty_post = Vec::new();
    let post = || {
        (HEIGHT - 36..HEIGHT - 2).map(|row| {
            let first = row * WIDTH + WIDTH / 2 + 37;
            first..first + 37
        })
    };
    let mut first_post = None;
    // Two animals have spawned before the first delivery in the forest
    // build. Roaming changes both the shared speed phase and later draws.
    let forest = cfg!(feature = "forest-wildlife");
    let first_load = if forest { 198 } else { 196 };
    for t in 1..=50_000 {
        let changes = a.step();
        assert_eq!(changes, b.step());
        for c in changes {
            assert!(
                matches!(
                    c.outcome,
                    Outcome::Build(Ok(_)) | Outcome::Found(Ok(_)) | Outcome::Adjusted(Some(_))
                ),
                "{c:?}"
            );
        }
        // The first order is reserved before assignment. The load
        // still needs to cross the road after the builder sets out.
        if matches!(t, 15 | 47) || t == first_load - 1 || t == first_load {
            let mill = a
                .logistics()
                .unwrap()
                .building_at(Node { x: 15, y: 51 })
                .unwrap();
            assert_eq!(mill.stage, Stage::Construction);
            assert_eq!(mill.assigned.is_some(), t >= 47);
            assert!(mill.inbound[Board as usize] + mill.inbound[Stone as usize] > 0);
            assert_eq!(
                mill.stock[Board as usize] + mill.stock[Stone as usize] > 0,
                t == first_load
            );
            if t == first_load {
                assert_eq!(
                    a.logistics().unwrap().wildlife().count(),
                    if forest { 2 } else { 0 }
                );
            }
        }
        // Block 18 has 47 mature trees. Its second birth slot at 146 seconds
        // is the first extra v3 birth here, before worker speeds diverge.
        if forest && matches!(t, 1167 | 1168) {
            let l = a.logistics().unwrap();
            assert_eq!(l.wildlife().count(), if t == 1167 { 5 } else { 6 });
            if t == 1168 {
                assert_eq!(l.wildlife().last().unwrap().1.node, Node { x: 32, y: 22 });
            }
        }
        if first_post.is_none() && a.logistics().unwrap().mailbox().fresh() {
            first_post = Some(t);
        }
        if matches!(t, 1 | 6500 | 15000 | 50000) {
            let frame = scene.draw_play(home, 3, &a, &flags, &workers, &ui);
            assert!(frame == Renderer::new(w, &g).draw_play(home, 3, &a, &flags, &workers, &ui));
            // Shared mine meals move the first depletion past 15,000.
            // Check the final scene with and without its mail indicator.
            if t == 1 {
                empty_post = post().map(|r| frame[r].to_vec()).collect();
            }
            assert_eq!(a.logistics().unwrap().mailbox().fresh(), t == 50000);
            if t == 50000 {
                let expected = if forest {
                    0x3a6e5dce02366160
                } else {
                    0x7457d531e82c343c
                };
                assert_eq!(pixel_hash(frame), expected);
            }
            let mut original = frame.to_vec();
            for (r, empty) in post().zip(&empty_post) {
                original[r].copy_from_slice(empty);
            }
            hashes.push(pixel_hash(&original));
            assert!(
                a.checkpoint() == b.checkpoint(),
                "rendering changed tick {t}"
            );
        }
    }
    assert_eq!(first_post, Some(if forest { 17_037 } else { 17_373 }));
    let expected = if forest {
        [
            0x9b06f7ee0c8623e3,
            0xe9bbfdce497f9124,
            0xe42024311b3193b9,
            0x47fa98c44a335ab4,
        ]
    } else {
        [
            0x9b06f7ee0c8623e3,
            // M016.7 changes traffic and work phases after freight starts.
            0x5e13ccc410984552,
            0xe61e611c43d7174a,
            0x573e6d702cfa7e68,
        ]
    };
    assert_eq!(hashes, expected);
    let l = a.logistics().unwrap();
    assert_eq!(l.economy().built, 12);
    assert!(l
        .buildings()
        .all(|b| b.stage == Stage::Ready && b.staffed()));
    let p = l.production_stats();
    println!("production={p:?}, deliveries={}", l.counts().delivered);
    assert_eq!(l.counts().delivered, if forest { 912 } else { 905 });
    assert_eq!((p.extracted, p.tools), (53, 26));
    assert_eq!(
        p.extracted,
        p.used[Fish as usize] + p.used[Bread as usize] + p.used[Ham as usize]
    );
    assert_eq!(
        p.extracted,
        p.produced[Ore as usize] + p.produced[Coal as usize]
    );
    assert_eq!(l.buildings().filter(|b| b.exhausted).count(), 2);
    for m in [Grain, Flour, Water, Bread, Pork, Ham, Coal, Ore, Iron] {
        assert!(p.produced[m as usize] > 0, "{m:?}");
    }
    // Prove both freshly produced meals and freshly mined ore were used.
    assert!(p.used[Bread as usize] > u64::from(initial[Bread as usize]));
    assert!(p.tools > u64::from(initial[Ore as usize]) + u64::from(initial[Iron as usize]));
    assert_eq!(
        p.tools,
        p.stored[Tongs as usize..=Bow as usize].iter().sum::<u64>()
    );
    assert_eq!(l.stalled(2400).count(), 0);
}

#[test]
#[ignore = "requires German Gold game files"]
fn economy_menu_construction_and_priority_clicks_use_commands() {
    use coloniae::{
        assets::InterfaceArt,
        logistics::{BuildingKind, GoldStart, Material, Priority, Stock, ECONOMY_MAP},
        render::Interface,
        sim::replay::Outcome,
    };
    let dir = root();
    let mut m = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let g = Graphics::load(&dir, m.set).unwrap();
    let flags = FlagSprites::load(&dir, m.set).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &g).unwrap());
    let mut run = Replay::with_hq(
        &mut m.world,
        g.rules(),
        m.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let at = Node { x: 15, y: 51 };
    let mut camera = Camera::at_site(run.world(), run.network(), at);
    let before = run.checkpoint();
    let mut click = |p| {
        let cmd = ui.input(&run, &mut camera, &flags, Some(p), true, false);
        assert!(ui
            .input(&run, &mut camera, &flags, Some(p), true, false)
            .is_none());
        let release = ui.input(&run, &mut camera, &flags, Some(p), false, false);
        assert!(cmd.is_none() || release.is_none());
        cmd.or(release)
    };
    assert_eq!(click((490, 749)), None);
    assert_eq!(click((456, 309)), None);
    let food = click((588, 415)).unwrap();
    assert_eq!(
        food,
        Command::Adjust {
            player: 0,
            which: Priority::Input(BuildingKind::IronMine, Material::Fish),
            up: true
        }
    );
    assert_eq!(click((408, 265)), None);
    assert_eq!(click((568, 309)), None);
    let tool = click((568, 206)).unwrap();
    assert_eq!(
        tool,
        Command::Adjust {
            player: 0,
            which: Priority::Tool(Material::Tongs),
            up: true
        }
    );
    assert_eq!(click((438, 177)), None);
    assert_eq!(click((490, 749)), None);
    assert_eq!(click((512, 384)), None);
    let well = click((617, 498)).unwrap();
    assert_eq!(
        well,
        Command::Found {
            player: 0,
            at,
            kind: BuildingKind::Well
        }
    );
    assert!(before == run.checkpoint());
    for (sequence, command) in [food, tool, well].into_iter().enumerate() {
        run.schedule(
            Stamp {
                tick: 1,
                sequence: sequence as u32,
            },
            command,
        )
        .unwrap();
    }
    let results = run.step();
    assert_eq!(results[0].outcome, Outcome::Adjusted(Some(80)));
    assert_eq!(results[1].outcome, Outcome::Adjusted(Some(20)));
    assert!(matches!(results[2].outcome, Outcome::Found(Ok(_))));
}

#[test]
#[ignore = "requires German Gold game files"]
fn gold_distribution_tabs_buttons_and_non_interactive_bars() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, PriorityGroup, Stock},
        render::Interface,
    };
    let dir = root();
    let mut m = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, m.set).unwrap();
    let flags = FlagSprites::load(&dir, m.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &g).unwrap());
    let run = Replay::with_hq(
        &mut m.world,
        g.rules(),
        m.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut camera = Camera::at(run.world(), Node { x: 33, y: 39 });
    let mut renderer = Renderer::new(run.world(), &g);
    let mut hashes = Vec::new();
    let before = run.checkpoint();
    macro_rules! sample {
        ($point:expr,$left:expr) => {
            ui.input(&run, &mut camera, &flags, Some($point), $left, false)
        };
    }
    macro_rules! click {
        ($p:expr) => {{
            assert_eq!(sample!($p, true), None);
            assert_eq!(sample!($p, true), None);
            sample!($p, false)
        }};
    }
    macro_rules! capture {
        () => {{
            let frame = renderer.draw_play(camera, 3, &run, &flags, &workers, &ui);
            assert!(
                frame
                    == Renderer::new(run.world(), &g)
                        .draw_play(camera, 3, &run, &flags, &workers, &ui)
            );
            hashes.push(pixel_hash(frame));
        }};
    }
    ui.toggle_priorities();
    for (i, group) in PriorityGroup::GOODS.into_iter().enumerate() {
        let tab = (427 + 34 * i as i32, 294);
        assert_eq!(click!(tab), None);
        sample!((662, 350), false);
        capture!();
        for (row, &which) in group.rows().iter().enumerate() {
            let y = 347 + 34 * row as i32;
            assert_eq!(click!((510, y)), None);
            for (x, up) in [(437, false), (588, true)] {
                assert_eq!(
                    click!((x, y)),
                    Some(Command::Adjust {
                        player: 0,
                        which,
                        up
                    })
                );
            }
        }
        assert_eq!(
            click!((592, 480)),
            Some(Command::ResetPriorities { player: 0, group })
        );
    }
    let plus = (588, 347);
    sample!(plus, false);
    capture!();
    assert_eq!(sample!(plus, true), None);
    capture!();
    assert_ne!(hashes[6], hashes[7]);
    sample!((430, 347), true);
    assert_eq!(sample!((430, 347), false), None);
    sample!(plus, true);
    sample!((700, 470), true);
    sample!(plus, true);
    assert_eq!(
        sample!(plus, false),
        Some(Command::Adjust {
            player: 0,
            which: PriorityGroup::Water.rows()[0],
            up: true
        })
    );
    // Title drag, collapse and restore. The controls must move with the frame.
    sample!((512, 266), true);
    sample!((412, 166), true);
    sample!((412, 166), false);
    assert_eq!(click!((515, 165)), None);
    capture!();
    assert_eq!(click!((515, 165)), None);
    assert!(matches!(
        click!((488, 247)),
        Some(Command::Adjust { up: true, .. })
    ));
    assert_eq!(click!((330, 381)), None);
    capture!();
    assert!(ui.dismiss());
    assert!(ui.dismiss());
    assert!(!ui.dismiss());
    ui.toggle_main();
    sample!((568, 309), false);
    capture!();
    assert_eq!(click!((568, 309)), None);
    sample!((456, 263), false);
    capture!();
    assert_eq!(
        click!((561, 567)),
        Some(Command::ResetPriorities {
            player: 0,
            group: PriorityGroup::Tools
        })
    );
    assert!(ui
        .input(&run, &mut camera, &flags, Some((476, 378)), false, true)
        .is_none());
    assert!(ui.dismiss());
    assert!(!ui.dismiss());
    assert!(before == run.checkpoint());
    assert_eq!(
        hashes,
        [
            0x16f0ee1fb80207c3,
            0x198b21905650cdde,
            0xbfb1f6e70964da25,
            0x55fab05898b277b8,
            0xd5ffaa4e0cdcb3f7,
            0xaa0f7e59932f7602,
            0x8bdef37a9f5c45bf,
            0x7542ce10987334ff,
            0x1184a18ecd108ef2,
            0x662424d97a994864,
            // Hauptauswahl with five live reports and the pointer on
            // Werkzeuge. The following tools panel is unchanged.
            0x3a8e1bb8fe293032,
            0x6220392033851dc3
        ]
    );
}

// Checksums of the actual German Gold 1.51 DOS output. No captured
// graphics, inventory contents or reconstructed source are test inputs.
#[test]
#[ignore = "requires German Gold game files"]
fn gold_dos_window_crops_match_native_rgb() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{schedule_timber, GoldStart, Stock},
        render::Interface,
    };
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &gfx).unwrap());
    let mut run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut c = Camera::at(run.world(), Node { x: 33, y: 39 });
    let mut scene = Renderer::new(run.world(), &gfx);
    macro_rules! click {
        ($p:expr) => {
            for left in [true, false] {
                assert_eq!(ui.input(&run, &mut c, &flags, Some($p), left, false), None);
            }
        };
    }
    let crop = |pixels: &[u32], x: usize, y: usize, w: usize, h: usize| {
        let area: Vec<_> = (y..y + h)
            .flat_map(|i| pixels[i * WIDTH + x..i * WIDTH + x + w].iter().copied())
            .collect();
        pixel_hash(&area)
    };
    macro_rules! frame {
        () => {
            scene.draw_play(c, 3, &run, &flags, &workers, &ui)
        };
    }
    // Inventory values differ between the campaign and the sandbox.
    click!((467, 310));
    assert_eq!(crop(frame!(), 507, 92, 167, 48), 0xd215e808f3824a51);
    // DOS 640×480 stock controls at (409,354). Selection changes
    // the interior shade independently of hover and press.
    assert_eq!(crop(frame!(), 523, 427, 137, 32), 0xe7cb1096a05f53bd);
    click!((590, 443));
    ui.input(&run, &mut c, &flags, Some((440, 310)), false, false);
    assert_eq!(crop(frame!(), 523, 427, 137, 32), 0x036b71d715d98274);
    click!((590, 477));
    assert_eq!(crop(frame!(), 507, 92, 167, 48), 0x4b7d4344482f6e1e);
    assert!(ui.dismiss());
    ui.input(&run, &mut c, &flags, Some((512, 384)), true, false);
    ui.reposition_pointer(|p| {
        assert_eq!(p, (653, 418));
        true
    });
    ui.input(&run, &mut c, &flags, Some((653, 418)), false, false);
    assert_eq!(crop(frame!(), 552, 335, 202, 138), 0x5e410f8e6c7b0976);
    assert!(ui.dismiss());
    ui.toggle_priorities();
    ui.input(&run, &mut c, &flags, None, false, false);
    // The DOS pointer overlaps the bottom right corner below this crop.
    assert_eq!(crop(frame!(), 399, 256, 226, 202), 0xdb638567cc014176);
    assert!(ui.dismiss());
    schedule_timber(&mut run).unwrap();
    for t in 1..=1430 {
        run.step();
        if t == 21 {
            click!((428, 412));
            // The order shows the commissioned house until completion.
            assert_eq!(crop(frame!(), 468, 305, 226, 147), 0x245c724c49857db6);
        }
    }
    ui.input(&run, &mut c, &flags, Some((428, 412)), false, false);
    assert_eq!(ui.selection(), None);
    click!((428, 412));
    assert_eq!(crop(frame!(), 468, 305, 226, 147), 0x0cae38b1e0876605);
}

#[test]
#[ignore = "requires German Gold game files"]
fn construction_orders_match_dos_through_supply_building_and_hover() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{BuildingKind::*, GoldStart, Material, Stage, Stock},
        render::Interface,
        roads::Edit,
        world::Ground,
    };
    let dir = root();
    let gfx = Graphics::load(&dir, 0).unwrap();
    let flags = FlagSprites::load(&dir, 0).unwrap();
    let art = Workers::load(&dir, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&dir, Stock::High).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let home = Node { x: 16, y: 16 };
    let site = Node { x: 22, y: 16 };
    // Full 226 x 194 German DOS crops, including the hand in the second
    // capture. Only the local pointer position and RGB hashes are retained.
    for (kind, (dx, dy), plain, hover) in [
        (
            Woodcutter,
            (110, 109),
            0xce9af407cbd5992d,
            0x49534643dbc75a91,
        ),
        (Hunter, (114, 119), 0x485aa3c236363c96, 0x10c16e571e9a2002),
        (Sawmill, (102, 110), 0xcc7d80ec1dc16c78, 0x81dfb046a4f75986),
    ] {
        let mut world = World::new(32, 32).unwrap();
        let mut run = Replay::with_hq(&mut world, &rules, home, stock.clone(), 1234).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&dir, &gfx).unwrap());
        let mut renderer = Renderer::new(run.world(), &gfx);
        let mut camera = Camera::at_site(run.world(), run.network(), site);
        let build = |edit| Command::Build { player: 0, edit };
        let orders = std::iter::once(Command::BeginLand {
            player: 0,
            at: home.adjacent(Direction::SouthEast),
        })
        .chain(std::iter::repeat_n(build(Edit::Step(Direction::East)), 6))
        .chain([
            build(Edit::Finish),
            Command::Found {
                player: 0,
                at: site,
                kind,
            },
        ]);
        for (i, command) in orders.enumerate() {
            run.schedule(
                Stamp {
                    tick: 1,
                    sequence: i as u32,
                },
                command,
            )
            .unwrap();
        }
        let center = (512, 384);
        let hand = (552 + dx, 277 + dy);
        let panel = |frame: &[u32]| {
            let crop: Vec<_> = (277..471)
                .flat_map(|y| frame[y * WIDTH + 552..y * WIDTH + 778].iter().copied())
                .collect();
            pixel_hash(&crop)
        };
        let mut checked = [false; 6];
        for tick in 1..=3000 {
            run.step();
            let b = run.logistics().unwrap().building_at(site).unwrap();
            let delivered = b.built[1] + b.built[2] + b.stock[1] + b.stock[2];
            let cost = b.cost(Material::Board) + b.cost(Material::Stone);
            let state = match (b.stage, b.progress()) {
                (Stage::Ready, _) => 5,
                (_, 100) => 4, // Last animation step, still a construction site.
                _ if delivered == 0 => 0,
                _ if delivered < cost => 1,
                _ if b.stock[1] + b.stock[2] > 0 => 2,
                _ => 3,
            };
            if checked[state] {
                continue;
            }
            checked[state] = true;
            let before = run.checkpoint();
            let mut input = |ui: &mut Interface, pos, left| {
                assert_eq!(
                    ui.input(&run, &mut camera, &flags, Some(pos), left, false),
                    None
                );
            };
            if tick == 1 {
                input(&mut ui, center, true);
                input(&mut ui, center, false);
            }
            if state == 5 {
                input(&mut ui, (584, 438), false);
                assert_eq!(ui.selection(), None);
                input(&mut ui, center, true);
                input(&mut ui, center, false);
            }
            assert_eq!(ui.selection(), Some(site));
            for (p, expected) in [(center, plain), (hand, hover)] {
                assert_eq!(
                    ui.input(&run, &mut camera, &flags, Some(p), false, false),
                    None
                );
                let frame = renderer.draw_play(camera, 3, &run, &flags, &art, &ui);
                if state != 5 {
                    assert_eq!(
                        panel(frame),
                        expected,
                        "{kind:?}, tick {tick}, pointer {p:?}"
                    );
                } else if kind == Sawmill && p == center {
                    assert_eq!(panel(frame), 0xabc6137708c2ed26);
                } else {
                    assert_ne!(panel(frame), expected);
                }
            }
            if state == 4 && kind == Hunter {
                // Capture ends on completion even while the help control is held.
                for (left, hash) in [(false, 0xa88c8da95b4f0213), (true, 0xfaf63f178b9e448f)] {
                    assert_eq!(
                        ui.input(&run, &mut camera, &flags, Some((584, 438)), left, false),
                        None
                    );
                    assert_eq!(
                        panel(renderer.draw_play(camera, 3, &run, &flags, &art, &ui)),
                        hash
                    );
                }
            }
            assert!(before == run.checkpoint());
            if state == 5 {
                break;
            }
        }
        assert!(checked.into_iter().all(|v| v), "{kind:?} {checked:?}");
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn native_saves_resume_real_economies_with_future_commands() {
    use coloniae::{
        logistics::{schedule_economy, GoldStart, Stock, ECONOMY_MAP},
        sim::replay::{
            save::{Save, Scenario},
            Command, Stamp,
        },
    };
    let dir = root();
    let rules = WorldRules::load(&dir).unwrap();
    let stock = GoldStart::load(&dir, Stock::Normal).unwrap();
    for seed in [1234, 0xdeadbeef, 91] {
        let start = |m: &mut Map| m.start.unwrap();
        let mut a = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
        let mut b = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
        let node = start(&mut a);
        let mut live = Replay::with_hq(&mut a.world, &rules, node, stock.clone(), seed).unwrap();
        let new = Replay::with_hq(&mut b.world, &rules, node, stock.clone(), 0).unwrap();
        schedule_economy(&mut live).unwrap();
        for tick in [33, 337, 1905, 7650, 11520, 12600] {
            live.schedule(Stamp { tick, sequence: 99 }, Command::DrawForTest)
                .unwrap();
        }
        let mut loaded = None;
        let mut saves = 0;
        for tick in 0..14000 {
            if tick % 137 == 0 || matches!(tick, 1 | 31 | 189 | 240 | 347 | 11518 | 11519 | 11520) {
                let bytes = Save::capture(&live, ECONOMY_MAP, Scenario::Economy)
                    .unwrap()
                    .encode()
                    .unwrap();
                let restored = Save::decode(&bytes)
                    .unwrap()
                    .resume(&new)
                    .unwrap_or_else(|e| panic!("seed {seed} tick {tick}: {e}"));
                assert_eq!(live.checkpoint(), restored.checkpoint());
                assert_eq!(
                    bytes,
                    Save::capture(&restored, ECONOMY_MAP, Scenario::Economy)
                        .unwrap()
                        .encode()
                        .unwrap()
                );
                loaded = Some(restored);
                saves += 1;
            }
            let copy = loaded.as_mut().unwrap();
            assert_eq!(live.step(), copy.step());
            if tick % 137 == 136 || tick % 37 == 0 {
                assert_eq!(live.checkpoint(), copy.checkpoint());
            }
        }
        assert_eq!(live.checkpoint(), loaded.unwrap().checkpoint());
        println!("native seed={seed} round_trips={saves} ticks=14000");
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn gold_save_and_load_frames_match_german_dos_at_native_pixel_scale() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, Stock},
        render::{FileAction, FileDialog, FileMode, Interface, Interval},
    };
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &gfx).unwrap());
    let c = Camera::at(run.world(), Node { x: 33, y: 39 });
    let mut scene = Renderer::new(run.world(), &gfx);
    let unchanged = run.checkpoint();
    let crop = |pixels: &[u32], top: usize, h: usize| {
        let area: Vec<_> = (top..top + h)
            .flat_map(|i| pixels[i * WIDTH + 387..i * WIDTH + 637].iter().copied())
            .collect();
        pixel_hash(&area)
    };
    // Hashes from 640 x 480 German DOS windows. Omit only the band
    // containing the three machine-specific descriptions. No saves needed.
    for (mode, top, height, title, body) in [
        (
            FileMode::Load,
            224,
            320,
            0x27ecb5e9a9faeaf6,
            0xd5c5a7368e9b9ad6,
        ),
        (
            FileMode::Save,
            214,
            340,
            0x2f6fc2f938f17102,
            0x383a660c58cef041,
        ),
    ] {
        ui.files = Some(FileDialog::new(mode, Default::default(), Interval::Off));
        assert_eq!(ui.files_input(Some((352, 354)), false, false), None);
        let frame = scene.draw_play(c, 3, &run, &flags, &workers, &ui);
        assert_eq!(crop(frame, top, 22), title);
        assert_eq!(crop(frame, top + 88, height - 88), body);
    }
    let slot = Some((456, 312));
    for (left, hash) in [(false, 0xc1fe9fb3d3159743), (true, 0xfdae61f5310addae)] {
        assert_eq!(ui.files_input(slot, left, false), None);
        assert_eq!(
            crop(scene.draw_play(c, 3, &run, &flags, &workers, &ui), 302, 252),
            hash
        );
    }
    assert_eq!(ui.files_input(None, false, false), None);
    let rate = Some((472, 524));
    assert_eq!(ui.files_input(rate, true, false), None);
    assert_eq!(
        ui.files_input(rate, false, false),
        Some(FileAction::SetInterval(Interval::Minutes15))
    );
    ui.files.as_mut().unwrap().interval = Interval::Minutes15;
    assert_eq!(
        crop(scene.draw_play(c, 3, &run, &flags, &workers, &ui), 302, 252),
        0x02da568e607be0b5
    );
    assert_eq!(ui.files_input(slot, false, true), Some(FileAction::Cancel));
    assert_eq!(unchanged, run.checkpoint());
}

#[test]
#[ignore = "requires German Gold game files"]
fn roman_tent_fog_and_diary_use_installed_graphics_without_changing_simulation() {
    use coloniae::{
        assets::{InterfaceArt, Mission, Workers},
        logistics::{GoldStart, Stock},
        render::Interface,
    };
    let root = root();
    let spec = Mission::load(&root, 1).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
    let mut run = Replay::mission(
        &mut map.world,
        gfx.rules(),
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut scene = Renderer::new(run.world(), &gfx);
    let at = Camera::at(run.world(), Node { x: 33, y: 39 });
    let mut hashes = vec![];
    for t in [0, 13] {
        while run.simulation().ticks() < t {
            run.step();
        }
        let before = run.checkpoint();
        let image = scene.draw_play(at, 3, &run, &flags, &workers, &ui);
        if t == 13 {
            // German 1.51 diary, 600×440, located at (20,20) on DOS
            // and (212,164) here. Compare yellow text masks in local cells.
            let ink = |y: usize, h: usize| {
                (y..y + h)
                    .map(|row| {
                        let offset = (164 + row) * 1024 + 212;
                        image[offset + 20..offset + 430]
                            .iter()
                            .filter(|&&px| (px >> 16) & 255 > 220 && (px >> 8) & 255 > 185)
                            .count()
                    })
                    .sum::<usize>()
            };
            assert_eq!(ink(242, 36), 0);
            assert_eq!(ink(278, 32), 1480);

            // PANEL_DARK shades the frame underneath the diary. At 1.25×
            // the mask and the diary itself should sample exactly the same
            // VGA pixels. A second draw must not re-shade the cached world.
            use coloniae::render::{Resolution, UiScale};
            let draw = |size| {
                let mut desktop =
                    Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
                desktop.set_ui_scale(UiScale::Auto);
                desktop.fit_ui(true);
                let mut renderer = Renderer::with_resolution(run.world(), &gfx, size);
                let cam = at.with_resolution(size);
                let frame = renderer
                    .draw_play(cam, 3, &run, &flags, &workers, &desktop)
                    .to_vec();
                assert_eq!(
                    frame.as_slice(),
                    renderer.draw_play(cam, 3, &run, &flags, &workers, &desktop)
                );
                frame
            };
            let vga = draw(Resolution::VGA);
            let scaled = draw(Resolution::ALL[1]);
            for y in 0..600 {
                for x in 0..800 {
                    let u = (2 * x + 1) * 2 / 5;
                    let v = (2 * y + 1) * 2 / 5;
                    if v < 10 || (24..616).contains(&u) && (24..456).contains(&v) {
                        assert_eq!(scaled[y * 800 + x], vga[v * 640 + u], "at {x},{y}");
                    }
                }
            }
        }
        hashes.push(pixel_hash(image));
        assert!(
            image == Renderer::new(run.world(), &gfx).draw_play(at, 3, &run, &flags, &workers, &ui)
        );
        assert!(before == run.checkpoint());
    }
    assert_eq!(ui.diary_input(Some((512, 560)), true, false, false), None);
    assert_eq!(ui.diary_input(Some((410, 560)), false, false, false), None);
    assert_eq!(ui.diary_input(Some((512, 560)), true, false, false), None);
    assert_eq!(
        ui.diary_input(Some((512, 560)), false, false, false),
        Some(false)
    );
    assert_eq!(ui.diary_input(Some((615, 560)), true, false, true), None);
    assert_eq!(
        ui.diary_input(Some((615, 560)), false, false, true),
        Some(true)
    );
    println!("campaign pixel hashes {hashes:?}");
    // Actors start with their own frame zero, then walk in map directions.
    assert!(run
        .logistics()
        .unwrap()
        .wildlife()
        .any(|(_, a)| a.motion.is_some()));
    // MISS200 starts the tent northwest of the centered entrance. This
    // also moves the initial sight disk relative to the old RTX-only base.
    assert_eq!(
        run.logistics().unwrap().depot().position,
        Node { x: 33, y: 38 }
    );
    assert_eq!(hashes, [0xa03eacf891fb1711, 0xf7bb0a599c7c50dd]);
}

#[test]
#[ignore = "requires German Gold game files"]
fn gold_options_audio_panels_documents_and_host_events() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, Stock},
        render::{AudioSettings, FileMode, HostRequest, Interface},
    };
    use minifb::Key;
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&dir, &gfx).unwrap());
    let mut c = Camera::at(run.world(), Node { x: 33, y: 39 });
    let mut scene = Renderer::new(run.world(), &gfx);
    let unchanged = run.checkpoint();
    // The F12 crop now includes the M015.5 language and scale controls.
    // Other crops retain the DOS reference. The DOS F12 driver was off.
    // Compare raw RGB, excluding
    // the leftmost ten columns only on pages touched by the DOS hand.
    ui.set_audio(AudioSettings {
        effects: false,
        fx_volume: 0,
        ..AudioSettings::default()
    });
    for (key, w, h, skip, expected) in [
        (Key::F12, 244, 434, 0, 0x46781276),
        (Key::F11, 222, 152, 0, 0xbb33e631),
        (Key::F10, 222, 62, 0, 0xcc79dddb),
        (Key::F8, 440, 400, 10, 0x5086d7e7),
        (Key::F9, 440, 400, 10, 0x23c1b748),
    ] {
        assert!(ui.option_key(key));
        let frame = scene.draw_play(c, 0, &run, &flags, &workers, &ui);
        let mut crc = crc32fast::Hasher::new();
        for y in (HEIGHT - h) / 2..(HEIGHT + h) / 2 {
            for x in (WIDTH - w) / 2 + skip..(WIDTH + w) / 2 {
                crc.update(&frame[y * WIDTH + x].to_be_bytes()[1..]);
            }
        }
        let hash = crc.finalize();
        assert_eq!(hash, expected, "{key:?} {hash:08x}");
        if skip > 0 {
            assert!(ui.document_open());
            assert!(ui.option_key(Key::PageDown));
            assert!(ui.option_key(Key::Up));
        }
        assert!(ui.dismiss());
    }
    macro_rules! click {
        ($x:expr,$y:expr,$right:expr) => {
            for down in [true, false] {
                assert_eq!(
                    ui.input(
                        &run,
                        &mut c,
                        &flags,
                        Some(($x, $y)),
                        down && !$right,
                        down && $right
                    ),
                    None
                );
            }
        };
        ($x:expr,$y:expr) => {
            click!($x, $y, false)
        };
    }
    ui.toggle_main();
    click!(510, 465);
    click!(425, 467);
    assert!(ui.audio().effects);
    click!(466, 467);
    assert_eq!(ui.audio().track, 0);
    click!(466, 467);
    for _ in 0..18 {
        click!(540, 507);
        click!(606, 529);
    }
    assert_eq!((ui.audio().music_volume, ui.audio().fx_volume), (0, 127));
    click!(606, 507);
    click!(540, 529);
    assert_eq!((ui.audio().music_volume, ui.audio().fx_volume), (8, 119));
    click!(551, 454);
    click!(472, 344);
    assert_eq!(ui.audio().track, 2);
    click!(472, 344);
    assert_eq!(ui.host_request(), Some(HostRequest::RestartMusic));
    click!(512, 435);
    assert_eq!(ui.audio().track, 0);
    click!(512, 347, true);
    click!(551, 476);
    click!(512, 384, true);
    click!(425, 417);
    assert_eq!(ui.host_request(), Some(HostRequest::Files(FileMode::Save)));
    assert!(ui.option_key(Key::F12));
    click!(425, 377);
    assert_eq!(ui.host_request(), Some(HostRequest::Files(FileMode::Load)));
    let audio = ui.audio();
    ui.after_load();
    assert_eq!(ui.audio(), audio);
    assert!(ui.option_key(Key::F12));
    click!(512, 563);
    click!(512, 379);
    assert_eq!(ui.host_request(), None);
    assert!(!ui.dismiss());
    assert!(ui.option_key(Key::F12));
    click!(512, 563);
    assert!(ui.option_key(Key::Enter));
    assert_eq!(ui.host_request(), Some(HostRequest::Leave));
    assert_eq!(ui.host_request(), None);
    assert!(run.checkpoint() == unchanged);
}

#[test]
#[ignore = "requires German Gold game files"]
fn akarte07_ordinary_store_exports_upgrade_and_staff_a_short_road() {
    use coloniae::{
        assets::Workers,
        logistics::{BuildingKind, GoldStart, Job, Manage, Policy, Stock, ECONOMY_MAP},
        roads::Edit,
        sim::replay::{
            save::{Save, Scenario},
            Outcome,
        },
    };
    let dir = root();
    let mut map = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let rules = WorldRules::load(&dir).unwrap();
    let start = GoldStart::load(&dir, Stock::Normal).unwrap();
    let stock = start.inventory().workers()[Job::Donkey as usize];
    let mut run = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), start, 1234).unwrap();
    let home = run.logistics().unwrap().depot().flag;
    let gate = run.network().flag(home).unwrap().position;
    for (sequence, edit) in [
        Edit::Begin(home, coloniae::roads::Kind::Land),
        Edit::Step(Direction::East),
        Edit::Step(Direction::East),
        Edit::Finish,
    ]
    .into_iter()
    .enumerate()
    {
        run.schedule(
            Stamp {
                tick: 1,
                sequence: sequence as u32,
            },
            Command::Build { player: 0, edit },
        )
        .unwrap();
    }
    run.schedule(
        Stamp {
            tick: 1,
            sequence: 4,
        },
        Command::Found {
            player: 0,
            at: Node { x: 14, y: 51 },
            kind: BuildingKind::Storehouse,
        },
    )
    .unwrap();
    run.schedule(
        Stamp {
            tick: 6000,
            sequence: 0,
        },
        Command::Manage(Manage::StoragePage(home, false, Policy::Export)),
    )
    .unwrap();
    for change in run.step() {
        assert!(matches!(
            change.outcome,
            Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))
        ));
    }
    let road = run.network().flag(home).unwrap().exits[Direction::East as usize].unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let art = Workers::load(&dir, &gfx, &flags).unwrap();
    let mut scene = Renderer::new(run.world(), &gfx);
    let camera = Camera::at(run.world(), Node { x: 14, y: 52 });
    let mut twin = None::<Replay>;
    let mut promotion = None;
    let mut loaded = None;
    // Sample the same six poses in both rulesets. Animals and workers
    // advance the same slope speed phase, so the trip duration can change.
    let (upgrade, departure, inside, frames) = if cfg!(feature = "forest-wildlife") {
        (
            20729,
            20758,
            20810,
            [
                0x93ae6db7, 0xc483b60c, 0x2ec80b09, 0x478334a4, 0x70ee0b47, 0xb8fc9e8b,
            ],
        )
    } else {
        (
            20683,
            20742,
            20796,
            [
                0xc64727f4, 0xf91639c8, 0x2e5fdc16, 0x6cf60323, 0x46153c4c, 0x4f6709cd,
            ],
        )
    };
    let samples = [
        departure - 2,
        departure - 1,
        departure,
        inside - 1,
        inside,
        inside + 1,
    ];
    for tick in 2..=21000 {
        let applied = run.step();
        if let Some(other) = &mut twin {
            assert_eq!(applied, other.step());
        }
        let net = run.network();
        let economy = run.logistics().unwrap();
        if net.upgraded(road) {
            promotion.get_or_insert(tick);
            assert_eq!(net.road_byte(gate) & 3, 2);
        } else {
            assert!(economy.road_donkey(road).is_none());
        }
        let carrying = economy.road_donkey(road).is_some_and(|id| {
            economy.workers().any(|w| {
                w.id == id && w.job == Job::Donkey && w.cargo.is_some() && w.motion.is_some()
            })
        });
        if carrying && loaded.is_none() {
            loaded = Some(tick);
            assert_eq!(
                economy.depot().stock.workers()[Job::Donkey as usize] + 1,
                stock
            );
        }
        // The animal picks up a stone, reaches the store, disappears
        // inside for one tick and emerges empty. See M013_DONKEYS.md.
        if let Some(i) = samples.iter().position(|&sample| tick == sample) {
            let id = economy.road_donkey(road).unwrap();
            let donkey = economy.workers().find(|w| w.id == id).unwrap();
            let cargo = donkey.cargo.map(|c| economy.ware(c).unwrap().material);
            assert_eq!(
                cargo,
                (1..=4)
                    .contains(&i)
                    .then_some(coloniae::logistics::Material::Stone)
            );
            assert_eq!(donkey.motion.is_some(), matches!(i, 2 | 3 | 5));
            let checkpoint = run.checkpoint();
            let frame = scene.draw_settlement(camera, 0, &run, &flags, &art);
            let mut crc = crc32fast::Hasher::new();
            for row in &frame.as_chunks::<WIDTH>().0[320..432] {
                for pixel in &row[408..616] {
                    crc.update(&pixel.to_be_bytes()[1..]);
                }
            }
            assert_eq!(crc.finalize(), frames[i], "pack delivery at tick {tick}");
            assert!(run.checkpoint() == checkpoint);
        }
        if (net.road_age(road) == Some(99) && twin.is_none()) || loaded == Some(tick) {
            if let Some(other) = &twin {
                assert!(other.checkpoint() == run.checkpoint());
            }
            let bytes = Save::capture(&run, ECONOMY_MAP, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            // By now all four history scales have begun sampling.
            assert_eq!(u16::from_le_bytes(bytes[8..10].try_into().unwrap()), 8);
            twin = Some(Save::decode(&bytes).unwrap().resume(&run).unwrap());
        }
    }
    assert_eq!((promotion, loaded), (Some(upgrade), Some(departure)));
    assert!(twin.unwrap().checkpoint() == run.checkpoint());
}

#[test]
#[ignore = "requires German Gold game files"]
fn roman_one_reaches_the_gate_by_construction_without_injected_ownership() {
    use coloniae::{
        assets::Mission,
        logistics::{
            campaign::{Order, ResultState},
            BuildingKind::*,
            GoldStart, Stock,
        },
        roads::Change,
        sim::replay::{
            save::{Save, Scenario},
            Outcome,
        },
    };
    let dir = root();
    let spec = Mission::load(&dir, 1).unwrap();
    let name = spec.path();
    let rules = WorldRules::load(&dir).unwrap();
    let mut map = Map::load(&dir.join(&name)).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    run.initialize_reserve();
    // Player plan. Connect each new entrance to an existing flag with
    // normal automatic construction. No stock, visibility or event edits.
    let at = |x, y| Node { x, y };
    for (tick, kind, site, to) in [
        (1, Woodcutter, at(29, 39), at(33, 39)),
        (2, Quarry, at(35, 38), at(33, 39)),
        (3, Sawmill, at(34, 40), at(33, 39)),
        // The tree at (28,40) is still standing at 6004 in this economy.
        // Build one tile west on open land instead.
        (6004, Forester, at(27, 40), at(30, 40)),
        (10006, Barracks, at(35, 30), at(35, 39)),
        (16007, Barracks, at(35, 23), at(35, 31)),
        (22008, Barracks, at(35, 17), at(36, 24)),
        (28009, Barracks, at(34, 10), at(36, 18)),
        (34010, Barracks, at(30, 4), at(34, 11)),
        (40011, Barracks, at(23, 3), at(30, 5)),
        (46012, Barracks, at(17, 5), at(24, 4)),
    ] {
        let gate = run.world().neighbour(site, Direction::SouthEast);
        for (sequence, command) in [
            Command::Found {
                player: 0,
                at: site,
                kind,
            },
            Command::BeginLand {
                player: 0,
                at: gate,
            },
            Command::RoadTo { player: 0, at: to },
        ]
        .into_iter()
        .enumerate()
        {
            run.schedule(
                Stamp {
                    tick,
                    sequence: sequence as u32,
                },
                command,
            )
            .unwrap();
        }
    }
    let advance = |run: &mut Replay, tick| {
        if let Some(c) = run.campaign().unwrap().diary() {
            run.schedule(
                Stamp { tick, sequence: 3 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
            return Some(c);
        }
        None
    };
    let mut twin = None::<Replay>;
    let mut entries = vec![];
    // The forester's new sites advance this replay by 20 ticks. Extra
    // wildlife changes later RNG draws. Keep the final 33-step restore.
    const VICTORY: u64 = if cfg!(feature = "forest-wildlife") {
        49_553
    } else {
        49_493
    };
    for tick in 1..=VICTORY {
        let chapter = run.campaign().unwrap();
        assert_eq!(chapter.result(), ResultState::Playing);
        if tick == 22_001 || tick == VICTORY - 32 {
            let bytes = Save::capture(&run, &name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            twin = Some(Save::decode(&bytes).unwrap().resume(&run).unwrap());
        }
        let diary = advance(&mut run, tick);
        entries.extend(diary);
        let actions = run.step();
        for action in &actions {
            assert!(
                matches!(
                    action.outcome,
                    Outcome::Found(Ok(_))
                        | Outcome::Build(Ok(Change::Preview(_) | Change::Built { .. }))
                        | Outcome::Campaign(Ok(()))
                ),
                "{action:?}"
            );
        }
        if let Some(other) = &mut twin {
            assert_eq!(advance(other, tick), diary);
            assert_eq!(other.step(), actions);
            if tick % 1000 == 0 || tick == VICTORY - 33 {
                assert!(run.checkpoint() == other.checkpoint(), "tick {tick}");
            }
        }
    }
    assert_eq!(entries, [0, 2, 4, 6, 30]);
    assert!(twin.unwrap().checkpoint() == run.checkpoint());
    assert_eq!(run.network().queries().owner(at(14, 8)), Some(0));
    let campaign = run.campaign().unwrap();
    assert_eq!(campaign.result(), ResultState::Victory);
    assert_eq!(campaign.unlocked(), 2);
}

#[test]
#[ignore = "requires German Gold game files"]
fn logical_modes_show_real_terrain_and_preserve_campaign_and_saves() {
    use coloniae::{
        assets::{InterfaceArt, Mission, Workers},
        logistics::{GoldStart, Stock},
        render::{Interface, Resolution},
        sim::replay::save::{Save, Scenario},
    };
    let dir = root();
    let spec = Mission::load(&dir, 1).unwrap();
    let name = spec.path();
    let mut map = Map::load(&dir.join(&name)).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        gfx.rules(),
        spec,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    for _ in 0..13 {
        run.step();
    }
    let world = run.world();
    let at = Camera::at(world, Node { x: 33, y: 39 });
    let save = |r: &Replay| {
        Save::capture(r, &name, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let bytes = save(&run);
    let initial = run.checkpoint();
    let mut reference = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    let mut centered = None;
    let mut diary = None;
    for mode in Resolution::ALL {
        let (w, h) = mode.size();
        let crop = |pixels: &[u32], width, height| {
            let x = (w - width) / 2;
            let y = (h - height) / 2;
            let mut rows = Vec::new();
            for row in y..y + height {
                rows.extend_from_slice(&pixels[row * w + x..row * w + x + width]);
            }
            pixel_hash(&rows)
        };
        let mut scene = Renderer::with_resolution(world, &gfx, mode);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx).unwrap(), mode);
        let mut c = at.with_resolution(mode);
        let pixels = scene.draw(c, 3, 7);
        assert_eq!(pixels.len(), w * h);
        // Pixel-identical central VGA area, with the wider map actually drawn.
        let center = crop(pixels, 640, 480);
        assert_eq!(*centered.get_or_insert(center), center, "{mode:?}");
        if w > 640 {
            assert!(pixels
                .chunks_exact(w)
                .any(|line| line[..(w - 640) / 2].iter().any(|&v| v != 0)));
        }
        let mut scene = Renderer::with_resolution(world, &gfx, mode);
        let image = scene.draw_play(c, 3, &run, &flags, &workers, &ui);
        let hash = crop(image, 600, 440);
        assert_eq!(*diary.get_or_insert(hash), hash, "{mode:?}");
        let (x, y) = mode.center();
        assert_eq!(ui.diary_input(Some((x, y + 175)), true, false, false), None);
        assert_eq!(
            ui.diary_input(Some((x, y + 175)), false, false, false),
            Some(false)
        );
        c = Camera::at_site(world, run.network(), Node::default()).with_resolution(mode);
        for (dx, dy) in [(-45, 0), (90, 0), (0, -36), (0, 72), (-89, -64)] {
            c.pan(world, dx, dy);
            let near = c.selected(world, run.network());
            assert_eq!(c.pick(world, run.network(), mode.center()), near);
            assert_eq!(
                c.pick(world, run.network(), c.screen(world, run.network(), near)),
                near
            );
            let mut clean = Renderer::with_resolution(world, &gfx, mode);
            assert!(
                scene.draw_play(c, 2, &run, &flags, &workers, &ui)
                    == clean.draw_play(c, 2, &run, &flags, &workers, &ui),
                "{mode:?} seam"
            );
        }
        assert!(run.checkpoint() == initial);
        assert!(save(&run) == bytes);
    }
    for _ in 0..64 {
        run.step();
        reference.step();
    }
    assert!(run.checkpoint() == reference.checkpoint());
}

#[test]
#[ignore = "requires German Gold game files"]
fn all_game_desktops_keep_ui_controls_centered_and_accessible() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, Stock},
        render::{FileDialog, FileEntry, FileMode, Interface, Interval, Resolution},
    };
    use minifb::Key;
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let start = map.start.unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        start,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let initial = run.checkpoint();
    let mut hashes = Vec::new();
    for mode in Resolution::ALL {
        let (w, h) = mode.size();
        let (x, y) = mode.center();
        let mut ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx).unwrap(), mode);
        let mut renderer = Renderer::with_resolution(run.world(), &gfx, mode);
        let mut c = Camera::at_site(run.world(), run.network(), start).with_resolution(mode);
        let mut cells = Vec::new();
        let mut draw = |c, ui: &Interface, width: usize, height: usize| {
            let image = renderer.draw_play(c, 2, &run, &flags, &workers, ui);
            let (u, v) = ((w - width) / 2, (h - height) / 2);
            let mut hash = crc32fast::Hasher::new();
            for row in v..v + height {
                for pixel in &image[row * w + u..row * w + u + width] {
                    hash.update(&pixel.to_le_bytes());
                }
            }
            cells.push(hash.finalize());
        };
        for key in [Key::F12, Key::F11, Key::F8] {
            assert!(ui.option_key(key));
            draw(c, &ui, 160, 100);
            assert!(ui.dismiss());
        }
        for file in [FileMode::Save, FileMode::Load] {
            ui.open_files(FileDialog::new(
                file,
                std::array::from_fn(|_| FileEntry::Empty),
                Interval::Off,
            ));
            draw(c, &ui, 250, if file == FileMode::Save { 340 } else { 320 });
            ui.files = None;
        }
        // German Gold 1.51, 640×480, crop (246,444) 148×34 including
        // the stone lip and hand. Drag off Hauptauswahl and back, release,
        // then toggle Bauhilfe. The pointer is relative to bottom center.
        for (dx, down, expected) in [
            (-140, false, 0xf9f5229277e04ca9),
            (-4, false, 0x0caa485088e0d55f),
            (-4, true, 0x917e322e67c3a34c),
            (33, true, 0x2f2b5daf312eb191),
            (-4, true, 0x917e322e67c3a34c),
            (-4, false, 0xef1e69ff0fffb743),
            (32, false, 0xf39c1eaf3c45ef1f),
            (32, true, 0x59b51f21bd459293),
            (32, false, 0xd08f2caa867f85d8),
            (-140, false, 0xf9f5229277e04ca9),
        ] {
            let p = (x + dx, h as i32 - 33);
            assert_eq!(ui.input(&run, &mut c, &flags, Some(p), down, false), None);
            let frame = renderer.draw_play(c, 2, &run, &flags, &workers, &ui);
            let strip: Vec<_> = (h - 36..h - 2)
                .flat_map(|row| {
                    let start = row * w + w / 2 - 74;
                    frame[start..start + 148].iter().copied()
                })
                .collect();
            assert_eq!(pixel_hash(&strip), expected, "{mode:?} {p:?} down={down}");
        }
        assert!(ui.dismiss());
        assert!(ui.aid_visible());
        for down in [true, false] {
            assert!(ui
                .input(&run, &mut c, &flags, Some((x, y)), down, false)
                .is_none());
        }
        assert_eq!(ui.selection(), Some(start));
        renderer.draw_play(c, 2, &run, &flags, &workers, &ui);
        assert!(ui.dismiss());
        hashes.push(cells);
        assert!(run.checkpoint() == initial);
    }
    assert!(hashes.windows(2).all(|a| a[0] == a[1]), "{hashes:?}");
}

#[test]
#[ignore = "requires German Gold game files"]
fn live_frames_match_fresh_worlds_and_sample_the_hand_without_moving_the_selection() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{GoldStart, Stock},
        render::{Interface, Resolution},
    };
    use minifb::Key;
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let start = map.start.unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        start,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    // Keep an actual loaded carrier on screen while the overlay keys and
    // substeps change, including a return to the tick boundary.
    coloniae::logistics::schedule_delivery(&mut run).unwrap();
    let moving = |run: &Replay| {
        run.logistics()
            .unwrap()
            .workers()
            .any(|w| w.motion.is_some() && w.cargo.is_some())
    };
    for _ in 0..512 {
        if moving(&run) {
            break;
        }
        run.step();
    }
    assert!(moving(&run));
    let mode = Resolution::ALL[3];
    let mut ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx).unwrap(), mode);
    let mut scene = Renderer::with_resolution(run.world(), &gfx, mode);
    let mut c = Camera::at_site(run.world(), run.network(), start).with_resolution(mode);
    let art = (&flags, &workers);
    for step in 0..15 {
        match step {
            1 => ui.toggle_aid(),
            2 => {
                ui.map_key(Key::C, false, &run, &mut c);
            }
            3 => {
                ui.map_key(Key::S, false, &run, &mut c);
            }
            4 => ui.toggle_priorities(),
            5 => ui.toggle_main(),
            6 => {
                ui.dismiss();
                ui.dismiss();
            }
            7 => c.pan(run.world(), 9, -11),
            8 => {
                run.step();
            }
            _ => {}
        }
        let before = run.checkpoint();
        ui.input(&run, &mut c, &flags, Some((208 + step, 120)), false, false);
        let mut fresh = Renderer::with_resolution(run.world(), &gfx, mode);
        for (cycle, fraction) in [(0, 0), (3, 7), (5, 15), (5, 15), (0, 0)] {
            scene.motion_substep(fraction);
            fresh.motion_substep(fraction);
            let frame = scene.draw_live(c, cycle, &run, art, &ui, || None);
            assert!(frame == fresh.draw_play(c, cycle, &run, &flags, &workers, &ui));
            assert_eq!(scene.cues(), fresh.cues());
        }
        assert!(run.checkpoint() == before);
    }
    let before = scene.draw_live(c, 0, &run, art, &ui, || None).to_vec();
    let moved = scene.draw_live(c, 0, &run, art, &ui, || Some((620, 340)));
    assert!(moved != before);
    for (i, _) in moved
        .iter()
        .zip(&before)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
    {
        let (x, y) = (i % 854, i / 854);
        assert!([(222, 120), (620, 340)]
            .iter()
            .any(|&(u, v)| (u..u + 32).contains(&x) && (v..v + 32).contains(&y)));
    }
    assert!(scene.draw_live(c, 0, &run, art, &ui, || None) == before);
    for at in [(200, 150), (251, 165)] {
        ui.input(&run, &mut c, &flags, Some(at), false, true);
        let live = scene.draw_live(c, 0, &run, art, &ui, || {
            panic!("drag hand must stay anchored")
        });
        let mut cold = Renderer::with_resolution(run.world(), &gfx, mode);
        assert!(live == cold.draw_play(c, 0, &run, &flags, &workers, &ui));
    }
}

#[test]
#[ignore = "requires German Gold and a private copy of Roman II at tick 49396"]
fn simultaneous_frontier_attacks_restore_and_account_for_both_sides() {
    use coloniae::{
        assets::{InterfaceArt, Workers},
        logistics::{campaign::Order, BuildingKind, GoldStart, Job, Stock},
        render::{Interface, Resolution},
        sim::replay::{save::Save, Outcome},
    };
    let Some(path) = std::env::var_os("S2_DISPATCH_SAVE") else {
        eprintln!("Set S2_DISPATCH_SAVE to the private M013 Roman II dispatch checkpoint");
        return;
    };
    let dir = root();
    let save = Save::read(std::path::Path::new(&path)).unwrap();
    let mut map = Map::load(&dir.join(save.map())).unwrap();
    let rules = WorldRules::load(&dir).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&dir).unwrap().unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let targets = [
        Node { x: 28, y: 22 },
        Node { x: 33, y: 27 },
        Node { x: 36, y: 31 },
    ];
    let troops = |run: &Replay| {
        run.overview().workers[Job::Private as usize..=Job::General as usize]
            .iter()
            .sum::<u32>()
    };
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let size = Resolution::ALL[3];
    let ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx).unwrap(), size);
    for (strong, wins) in [(false, 2), (true, 3)] {
        let mut run = Save::read(std::path::Path::new(&path))
            .unwrap()
            .resume(&base)
            .unwrap();
        let initial = troops(&run);
        let houses = run.overview().buildings[BuildingKind::Barracks as usize];
        for (i, target) in targets.into_iter().enumerate() {
            run.schedule(
                Stamp {
                    tick: save.tick() + 1,
                    sequence: i as u32,
                },
                Command::Campaign(Order::Sortie(target, 1, strong)),
            )
            .unwrap();
        }
        // Check a stationary view and a moving view across the same reveals.
        let camera = Camera::at_site(run.world(), run.network(), targets[1]).with_resolution(size);
        let mut pan = camera;
        let mut fixed = Renderer::with_resolution(run.world(), &gfx, size);
        let mut moving = Renderer::with_resolution(run.world(), &gfx, size);
        let mut resumed = None;
        for dt in 1..=1200 {
            let events = run.step();
            let tick = run.simulation().ticks();
            // Same frontier commands, including M014 warehouse orders in each save.
            let expected = match (strong, tick) {
                (false, 49938) => Some(0xfea4_8e9d),
                (false, 50002) => Some(0x05b4_6933),
                (true, 49938) => Some(0x57d9_9d9a),
                (true, 49970) => Some(0x6572_eb8c),
                (true, 50003) => Some(0x595a_acc9),
                _ => None,
            };
            if let Some(crc) = expected {
                let bytes = Save::capture(&run, save.map(), save.scenario())
                    .unwrap()
                    .encode()
                    .unwrap();
                assert_eq!(crc32fast::hash(&bytes), crc, "capture at {tick}");
            }
            if expected.is_some() || tick == 49937 || tick == 50004 {
                pan.pan(run.world(), 7, -3);
                for (scene, view) in [(&mut fixed, camera), (&mut moving, pan)] {
                    let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
                    assert!(
                        scene.draw_settlement(view, 3, &run, &flags, &workers)
                            == cold.draw_settlement(view, 3, &run, &flags, &workers),
                        "terrain or border mismatch at {tick}"
                    );
                    assert_eq!(scene.cues(), cold.cues());
                    for fraction in [0, 11, 15, 2, 0] {
                        scene.motion_substep(fraction);
                        cold.motion_substep(fraction);
                        assert!(
                            scene.draw_live(view, 3, &run, (&flags, &workers), &ui, || None)
                                == cold.draw_play(view, 3, &run, &flags, &workers, &ui),
                            "combat resample at {tick} fraction {fraction}"
                        );
                        assert_eq!(scene.cues(), cold.cues());
                    }
                }
            }
            if dt == 1 {
                assert_eq!(events.len(), 3);
                assert!(events
                    .iter()
                    .all(|e| matches!(e.outcome, Outcome::Campaign(Ok(())))));
                assert_eq!(run.campaign().unwrap().armies().len(), 3);
            }
            if let Some(copy) = &mut resumed {
                let copy: &mut Replay = copy;
                assert_eq!(events, copy.step());
            }
            if dt % 11 == 0 && !run.campaign().unwrap().armies().is_empty() {
                let bytes = Save::capture(&run, save.map(), save.scenario())
                    .unwrap()
                    .encode()
                    .unwrap();
                let copy = Save::decode(&bytes).unwrap().resume(&base).unwrap();
                assert!(run.checkpoint() == copy.checkpoint());
                resumed = Some(copy);
            }
        }
        assert!(run.checkpoint() == resumed.unwrap().checkpoint());
        let c = run.campaign().unwrap();
        assert!(c.armies().is_empty());
        assert_eq!(c.casualties(1), Some(wins));
        assert_eq!(c.casualties(0), Some(3 - wins));
        assert_eq!(troops(&run) + 3 - wins, initial);
        assert_eq!(
            run.overview().buildings[BuildingKind::Barracks as usize],
            houses + wins
        );
        for n in targets {
            let local = run.logistics().unwrap().building_at(n);
            let former = c.opponents().next().unwrap().building_at(n);
            assert_ne!(local.is_some(), former.is_some());
            assert!(run.network().queries().site(n).road_blocked);
            if let Some(post) = local {
                let gate = run.network().flag(post.flag).unwrap();
                assert_eq!(gate.flag.owner, 0);
                assert!(gate.exits.iter().all(Option::is_none));
            }
        }

        if strong {
            // Connect the same pair of flags used during the X11 playthrough.
            // With troops divided across three posts the last one receives
            // a private, so this also exercises real coin demand.
            use coloniae::logistics::{Location, Manage, Material};
            let post = targets[2];
            let flag = run.logistics().unwrap().building_at(post).unwrap().flag;
            assert!(!run.logistics().unwrap().management().coins(flag));
            let at = run.network().flag(flag).unwrap().position;
            for (i, cmd) in [
                Command::BeginLand { player: 0, at },
                Command::RoadTo {
                    player: 0,
                    at: Node { x: 26, y: 40 },
                },
                Command::Manage(Manage::Coins(flag, true)),
            ]
            .into_iter()
            .enumerate()
            {
                run.schedule(
                    Stamp {
                        tick: save.tick() + 1201,
                        sequence: i as u32,
                    },
                    cmd,
                )
                .unwrap();
            }
            let mut ranks = std::collections::BTreeSet::new();
            let mut carried = false;
            for tick in 1201..=15000 {
                let events = run.step();
                if tick == 1201 {
                    assert_eq!(events.len(), 3);
                    assert!(events[..2]
                        .iter()
                        .all(|e| matches!(e.outcome, Outcome::Build(Ok(_)))));
                    assert_eq!(events[2].outcome, Outcome::Campaign(Ok(())));
                }
                let l = run.logistics().unwrap();
                let c = run.campaign().unwrap();
                ranks.extend(c.ranks(post).iter().copied());
                if !carried
                    && l.wares().any(|(_, v)| {
                        v.target == flag
                            && v.material == Material::Coin
                            && matches!(v.location, Location::Carried(_))
                    })
                {
                    carried = true;
                    let bytes = Save::capture(&run, save.map(), save.scenario())
                        .unwrap()
                        .encode()
                        .unwrap();
                    let copy = Save::decode(&bytes).unwrap().resume(&base).unwrap();
                    assert!(copy.checkpoint() == run.checkpoint());
                    run = copy;
                }
            }
            assert!(carried);
            assert_eq!(ranks.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
            assert_eq!(run.campaign().unwrap().ranks(post), &[4]);
            assert!(run
                .network()
                .flag(flag)
                .unwrap()
                .exits
                .iter()
                .any(Option::is_some));
        }
    }
}

#[test]
#[ignore = "German Gold and Cozy small scenery"]
fn visual_scenery_coverage_tracks_active_shadows_and_fallbacks() {
    use coloniae::{
        assets::{VisualProfile, Visuals},
        render::Coverage,
        world::scenery::DECOR,
    };
    use std::{fs, path::Path};
    let root = root();
    let map = Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap();
    let report = |pack: &Visuals| {
        let gfx = Graphics::load(&root, 0).unwrap().with_visuals(pack);
        let mut scene = Renderer::new(&map.world, &gfx);
        scene.set_coverage(Coverage::Scenery, None, None, None);
        scene.draw(Camera::at(&map.world, Node { x: 19, y: 18 }), 0, 0);
        let mut out = vec![];
        scene.write_coverage(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    };
    let full = Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy")).unwrap();
    let csv = report(&full);
    let active = csv
        .lines()
        .filter(|l| l.contains(",scenery/"))
        .collect::<Vec<_>>();
    assert_eq!(active.len(), 16);
    assert!(active.iter().all(|l| l.contains(",Independent,,")));
    assert!(active
        .iter()
        .any(|l| l.contains("stone.chips.v0.f0,") && l.ends_with(",true,,")));
    for d in DECOR {
        assert!(!csv.contains(&format!("Scenery,{}.f0", d.role)));
    }
    for id in ["map.547", "map.548", "mis1.30", "mis4.0"] {
        assert!(csv.contains(&format!("Scenery,{id},")));
    }
    // A picture by itself leaves Gold 603 active. Neighbours still fall
    // back to both installed layers. Slot 651 is absent in MAP_0_Z.
    let dir = std::env::temp_dir().join(format!("coloniae-scenery-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::copy(
        "visuals/cozy/scenery/stone-chips.png",
        dir.join("chips.png"),
    )
    .unwrap();
    fs::write(dir.join("profile.toml"),"schema=1\nid='cozy'\n[[resource]]\nid='greenland.stone.chips'\nimage='chips.png'\ndensity=4\nanchor=[6,6]\n").unwrap();
    let pack = Visuals::load(VisualProfile::Cozy, &dir);
    fs::remove_dir_all(dir).unwrap();
    let csv = report(&pack.unwrap());
    for name in [
        "stone.chips.f0.shadow",
        "stone.small.f0",
        "stone.small.f0.shadow",
        "stone.moss.f0",
    ] {
        assert!(csv.contains(&format!("Scenery,{name},MAP_0_Z.LST,Gold,")));
    }
    assert!(!csv.contains("Scenery,stone.chips.f0,"));
    assert!(!csv.contains("Scenery,stone.moss.f0.shadow,"));
}
