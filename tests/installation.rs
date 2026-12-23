//! Opt-in, read-only tests for the German Gold installation described in
//! docs/ARCHAEOLOGY.md. Run in release mode. No window server required.
use settlers2_rs::assets::{Graphics, Map};
use settlers2_rs::render::{Camera, Renderer, HEIGHT, WIDTH};
use settlers2_rs::sim::Simulation;
use settlers2_rs::world::{Layer, Node};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("S2_DATA")
        .expect("set S2_DATA to the installation root")
        .into()
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_maps_and_terrain_pages() {
    let dir = root();
    let sets = [0, 1, 2].map(|n| Graphics::load(&dir, n).unwrap());
    let mut rendered = [0; 3];
    let mut mismatches = 0;
    let mut rejected = Vec::new();
    for folder in ["MAPS", "MAPS2", "MAPS3", "MAPS4"] {
        let mut paths: Vec<_> = std::fs::read_dir(dir.join("DATA").join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "WLD"))
            .collect();
        paths.sort();
        for path in paths {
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
    let mut sim = Simulation::default();
    let mut twin = sim;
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
        sim.step();
        twin.step();
        camera.pan(w, 448, 224);
        let frame = scene.draw(camera, sim.animation(), i + 1);
        if i == 0 {
            assert!(frame != first.as_slice());
        }
    }
    assert_eq!(camera.center_node(w), home);
    assert_eq!(sim, twin);
    assert!(scene.draw(camera, sim.animation(), 8) == first);
}

#[test]
#[ignore = "requires German Gold game files"]
fn scrolling_matches_full_redraw_at_each_seam() {
    let root = root();
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let w = &map.world;
    let mut scene = Renderer::new(w, &gfx);
    let mut camera = Camera::at(w, Node::default());
    scene.draw(camera, 0, 0);
    for (dx, dy) in [
        (-35, -16),
        (7, 12),
        (1, -1),
        (0, 100),
        (-360, 0),
        (448, 224),
        (-312, -401),
        (1024, 0),
        (3, -20),
    ] {
        camera.pan(w, dx, dy);
        let mut reference = Renderer::new(w, &gfx);
        let a = scene.draw(camera, 2, 1);
        let b = reference.draw(camera, 2, 1);
        let diff = a.iter().zip(b).filter(|(x, y)| x != y).count();
        assert_eq!(diff, 0, "scroll by {dx}, {dy}");
    }
}
