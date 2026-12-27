//! Private granite comparisons. Write captures outside the checkout.
use settlers2_rs::{
    assets::{FlagSprites, Graphics, Map, Mission, VisualProfile, Visuals, Workers},
    logistics::{campaign::Order, GoldStart, Stock},
    render::{Camera, Coverage, Renderer, Resolution, Zoom},
    sim::replay::{Command, Replay, Stamp},
    world::Node,
};
use std::{env, fs::File, io::Write, path::Path};

const SIZE: Resolution = Resolution::ALL[3];

fn rgb(pixels: &[u32]) -> Vec<u8> {
    pixels
        .iter()
        .flat_map(|p| {
            let [_, r, g, b] = p.to_be_bytes();
            [r, g, b]
        })
        .collect()
}

// Isolate each family and amount without changing any installed map.
fn meadow(objects: impl Fn(Node) -> u16) -> Map {
    let mut bytes = b"WORLD_V1.0".to_vec();
    bytes.resize(2342, 0);
    bytes.extend(10001u16.to_le_bytes());
    let rect = [0, 0, 0, 0, 32, 0, 32, 0];
    bytes.extend(rect);
    for layer in 0..14 {
        bytes.extend(10000u16.to_le_bytes());
        bytes.extend(rect);
        bytes.extend([1, 0, 0, 4, 0, 0]);
        for i in 0..1024 {
            let word = objects(Node {
                x: i % 32,
                y: i / 32,
            });
            bytes.push(match layer {
                0 => 10,
                1 | 2 => 8,
                4 => word as u8,
                5 => (word >> 8) as u8,
                9 => 7,
                12 => 64,
                _ => 0,
            });
        }
    }
    bytes.push(255);
    Map::decode(&bytes).unwrap()
}

fn views(root: &Path, gfx: &Graphics, dir: &Path) {
    std::fs::create_dir(dir).unwrap();
    let mut roman = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut run = Replay::mission(
        &mut roman.world,
        gfx.rules(),
        Mission::load(root, 1).unwrap(),
        GoldStart::load(root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    for tick in 1..=30 {
        if run.campaign().unwrap().diary().is_some() {
            run.schedule(
                Stamp { tick, sequence: 0 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
        }
        run.step();
    }
    let flags = FlagSprites::load(root, 0).unwrap();
    let actors = Workers::load(root, gfx, &flags).unwrap();
    let island = Map::load(&root.join("DATA/MAPS4/KARTE12.WLD")).unwrap();
    assert_eq!(island.set, 0);
    let stages = meadow(|n| match (n.x, n.y) {
        (11..=21, 14 | 18) if n.x % 2 == 1 => {
            (if n.y == 14 { 0xcc00 } else { 0xcd00 }) | ((n.x - 9) / 2) as u16
        }
        _ => 0,
    });
    for (name, at, world) in [
        ("stages", Node { x: 16, y: 16 }, &stages.world),
        ("roman", Node { x: 36, y: 42 }, run.world()),
        ("island", Node { x: 20, y: 10 }, &island.world),
        ("dense", Node { x: 100, y: 10 }, &island.world),
    ] {
        let mut scene = Renderer::with_resolution(world, gfx, SIZE);
        for zoom in [Zoom::ORIGINAL, Zoom::ALL[5]] {
            if name == "stages" && zoom != Zoom::ORIGINAL {
                continue;
            }
            let cam = Camera::at(world, at).with_resolution(SIZE).with_zoom(zoom);
            let pixels = if name == "roman" {
                scene.draw_settlement(cam, 0, &run, &flags, &actors)
            } else {
                scene.draw(cam, 0, 0)
            };
            let mut out =
                File::create_new(dir.join(format!("{name}-{}.ppm", u16::from(zoom)))).unwrap();
            writeln!(out, "P6\n854 480\n255").unwrap();
            out.write_all(&rgb(pixels)).unwrap();
        }
    }
    let world = &island.world;
    let mut scene = Renderer::with_resolution(world, gfx, SIZE);
    scene.set_coverage(Coverage::Granite, None, None, None);
    for y in (0..world.height()).step_by(48) {
        for x in (0..world.width()).step_by(48) {
            let cam = Camera::at(world, Node { x, y })
                .with_resolution(SIZE)
                .with_zoom(Zoom::ALL[0]);
            scene.draw(cam, 0, 0);
        }
    }
    scene
        .write_coverage(&mut File::create_new(dir.join("coverage.csv")).unwrap())
        .unwrap();
}

const HQ: Node = Node { x: 16, y: 16 };
const ROCK: Node = Node { x: 21, y: 14 };

fn quarry<'a>(map: &'a mut Map, gfx: &'a Graphics, stock: GoldStart) -> Replay<'a> {
    use settlers2_rs::{logistics::BuildingKind, roads::Edit, world::Direction::*};
    let mut run = Replay::with_hq(&mut map.world, gfx.rules(), HQ, stock, 1234).unwrap();
    let mut tick = 1;
    let mut order = |command| {
        run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
        tick += 1;
    };
    let mut at = HQ.adjacent(SouthEast);
    order(Command::BeginLand { player: 0, at });
    for _ in 0..3 {
        order(Command::Build {
            player: 0,
            edit: Edit::Step(East),
        });
        at = at.adjacent(East);
    }
    order(Command::Build {
        player: 0,
        edit: Edit::Finish,
    });
    order(Command::Found {
        player: 0,
        at: at.adjacent(NorthWest),
        kind: BuildingKind::Quarry,
    });
    run
}

// Probe actual production, then replay for the camera. No scripted removal,
// changes to the worker or extra stone in the starting inventory.
fn record(root: &Path, gfx: &Graphics, family: u16) {
    use settlers2_rs::{
        logistics::Material,
        sim::replay::{
            save::{Save, Scenario},
            Outcome,
        },
    };
    let stock = GoldStart::load(root, Stock::Normal).unwrap();
    let setup = || meadow(|n| if n == ROCK { family | 6 } else { 0 });
    let save = |r: &Replay| {
        Save::capture(r, "granite.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let mut control = setup();
    let mut scout = quarry(&mut control, gfx, stock.clone());
    let mut cuts = Vec::new();
    let mut end = 0u64;
    let stone = Material::Stone as usize;
    for tick in 1..=10000 {
        for cmd in scout.step() {
            assert!(
                matches!(cmd.outcome, Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))),
                "{cmd:?}"
            );
        }
        let stats = scout.logistics().unwrap().production_stats();
        if stats.quarried > cuts.len() as u64 {
            cuts.push(tick);
        }
        assert_eq!(stats.quarried, stats.produced[stone]);
        if stats.stored[stone] == 6 {
            end = tick;
            break;
        }
    }
    assert_eq!(cuts.len(), 6);
    assert_ne!(end, 0, "six stones never reached the HQ");
    let actors = FlagSprites::load(root, 0).unwrap();
    let workers = Workers::load(root, gfx, &actors).unwrap();
    let mut input = setup();
    let mut run = quarry(&mut input, gfx, stock);
    let mut scene = Renderer::with_resolution(run.world(), gfx, SIZE);
    let cam = Camera::at(run.world(), ROCK)
        .with_resolution(SIZE)
        .with_zoom(Zoom::ALL[5]);
    let mut index = 0;
    let mut twin = None::<Replay>;
    let mut stream = std::io::stdout().lock();
    for tick in 1..=end {
        let issued = run.step();
        if let Some(copy) = &mut twin {
            assert_eq!(copy.step(), issued);
            assert_eq!(copy.checkpoint(), run.checkpoint());
        }
        let left = 6 - cuts.partition_point(|&t| t <= tick) as u16;
        let object = run.network().queries().object(ROCK);
        assert_eq!(object, if left == 0 { 0 } else { family | left });
        if tick == cuts[2] {
            let bytes = save(&run);
            let restored = Save::decode(&bytes).unwrap().resume(&scout).unwrap();
            assert!(save(&restored) == bytes);
            assert_eq!(restored.checkpoint(), run.checkpoint());
            let mut cold = Renderer::with_resolution(restored.world(), gfx, SIZE);
            assert!(
                scene.draw_settlement(cam, 0, &run, &actors, &workers)
                    == cold.draw_settlement(cam, 0, &restored, &actors, &workers)
            );
            eprintln!(
                "save/load tick {tick} CRC32 {:08x}",
                crc32fast::hash(&bytes)
            );
            twin = Some(restored);
        }
        if tick + 92 < cuts[0] {
            continue;
        }
        let cut = cuts.contains(&tick);
        // Keep every strike. Compress the long return and dispatch waits.
        let stride = if cuts.iter().any(|&t| tick.abs_diff(t) <= 25) {
            1
        } else {
            6
        };
        if !cut && tick % stride != 0 && tick != end {
            continue;
        }
        if index == 0 || cut {
            eprintln!("frame {index} tick {tick} word {object:#06x}");
        }
        let pixels = scene.draw_settlement(cam, 0, &run, &actors, &workers);
        stream.write_all(&rgb(pixels)).unwrap();
        index += 1;
    }
    assert!(save(&scout) == save(&run) && save(&twin.unwrap()) == save(&run));
    let clear = meadow(|_| 0);
    let mut empty = Renderer::with_resolution(&clear.world, gfx, SIZE);
    let bare = empty.draw(cam, run.simulation().animation(), 0);
    let after = scene.draw_settlement(cam, 0, &run, &actors, &workers);
    for y in 106..266 {
        let start = y * 854 + 343;
        assert!(
            after[start..start + 192] == bare[start..start + 192],
            "residue on row {y}"
        );
    }
    eprintln!(
        "tick {end} frames {index} produced and stored 6 stones, clear node, save CRC32 {:08x}",
        crc32fast::hash(&save(&run))
    );
}

fn main() {
    let root = std::path::PathBuf::from(env::var_os("S2_DATA").unwrap());
    let pack = env::var_os("S2_PACK").unwrap_or_else(|| "visuals/cozy".into());
    let profile = env::args()
        .nth(1)
        .expect("gold or cozy")
        .parse::<VisualProfile>()
        .unwrap();
    let visuals = Visuals::load(profile, Path::new(&pack)).unwrap();
    let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&visuals);
    let output = env::args()
        .nth(2)
        .expect("unused output directory or cc/cd to record");
    match output.as_str() {
        "cc" => record(&root, &gfx, 0xcc00),
        "cd" => record(&root, &gfx, 0xcd00),
        _ => views(&root, &gfx, Path::new(&output)),
    }
}
