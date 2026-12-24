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
        let flags = FlagSprites::load(&dir, set).unwrap();
        settlers2_rs::assets::Workers::load(&dir, &sets[usize::from(set)], &flags).unwrap();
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

#[test]
#[ignore = "requires German Gold game files"]
fn hq_inventory_matches_source_aggregates_and_scaling() {
    use settlers2_rs::logistics::{GoldStart, Stock};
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
    use settlers2_rs::{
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
        let expected = match t {
            0 => 0x8ff17f9f64895e32u64,
            20 => 0x6d1aae33e605e045,
            78 => 0x87ad2ff3240a8d94,
            120 => 0x62527247c4b8d4f5,
            130 => 0x3a5e60eadbcd3651,
            161 => 0x3e03ea4bc129e329,
            187 => 0xf737ca15faf611de,
            218 => 0xda1736817f0b59d0,
            253 => 0xe9267b1cd9975e26,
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
    use settlers2_rs::{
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
    let tree = Node { x: 29, y: 41 };
    let mut steps = Vec::new();
    let mut progress = Vec::new();
    let mut chain = Vec::new();
    let mut board = None;
    let frames = [
        (21, 0x7815ca1755c5a60eu64),
        (480, 0xb56d296251dba77fu64),
        (810, 0x69cd4af9e3bf32d2u64),
        (1149, 0x1baab640f7c66ba7u64),
        (1430, 0xed3d5d8d05ce7029u64),
        (1435, 0xda86a983a16ca439u64),
        (1700, 0xca0bee7715cd19e3u64),
        (2204, 0x1144d33a80186f57u64),
        (2637, 0x2a3eb8785ca61deeu64),
        (2900, 0x6d84a402806c7469u64),
        (3117, 0x8ddff3007dfe3321u64),
        (3213, 0x804a9bcf67bbfc2cu64),
        (3360, 0x206df67c6d022403u64),
    ];
    for t in 1..=3360 {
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
            scene.draw_settlement(pan, 5, &run, &flags, &art);
            let pixels = scene.draw_settlement(camera, 0, &run, &flags, &art);
            let mut fresh = Renderer::new(world, &gfx);
            assert!(
                pixels == fresh.draw_settlement(camera, 0, &run, &flags, &art),
                "stale redraw {t}"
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
        [1, 658, 1149, 1435, 2637, 3117, 3360]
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
    assert_eq!(e.first_return, Some((3360, tree, board.unwrap())));
    assert_eq!(
        (e.boards_used, e.stones_used, e.felled, e.logs_used),
        (4, 2, 3, 2)
    );
    assert_eq!(&l.depot().stock.wares()[..3], &[23, 41, 66]);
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
    use settlers2_rs::assets::{Decoration, InterfaceArt};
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
    use settlers2_rs::{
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
    click(&mut ui, &mut c, (467, 675));
    hashes.push(draw(&mut scene, c, &ui));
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
    shifted.pan(w, 128, 64);
    assert_eq!(c, shifted);
    hashes.push(draw(&mut scene, c, &ui));
    ui.input(&run, &mut c, &flags, None, false, false);
    assert_eq!(draw(&mut scene, home, &ui), hashes[1]);
    assert!(state == run.checkpoint());
    assert_eq!(
        hashes,
        [
            0x887bab68b6639391,
            0xa69c6f7bd61d995f,
            0xe59f74247fba04a1,
            0x35e0146ea7026ad3,
            0x878e3384d53cb0c0
        ]
    );
}
