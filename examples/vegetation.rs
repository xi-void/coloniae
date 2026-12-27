//! Private review. Pipe 854x480 RGB24 frames to ffmpeg at 16 fps.
//! The mixed grove and worker controls exist only in this example.
use settlers2_rs::{
    assets::{FlagSprites, Graphics, Map, VisualProfile, Visuals, Workers},
    logistics::{BuildingKind, GoldStart, Stock},
    render::{Camera, Coverage, Renderer, Resolution, Zoom},
    roads::Edit,
    sim::replay::{Command, Outcome, Replay, Stamp},
    world::{
        vegetation::{DECOR, FADING, FIELDS, TREES},
        Direction::*,
        Node, WorldRules,
    },
};
use std::{
    env,
    fs::File,
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};

const SIZE: Resolution = Resolution::ALL[3];
const CENTER: Node = Node { x: 16, y: 16 };

fn meadow(mixed: bool) -> Map {
    let mut words = [0u16; 1024];
    if mixed {
        // A belt of trees around the clearing leaves each specimen readable.
        // This spatial pattern is a fixed test layout, independent of game RNG.
        for (i, word) in words.iter_mut().enumerate() {
            let (x, y) = (i % 32, i / 32);
            let edge = x.abs_diff(16) * 2 + y.abs_diff(16);
            let patch = (x * 71 + y * 53 + x * y * 11) % 101;
            if edge >= 15 || !(12..=21).contains(&y) {
                if patch < 49 {
                    let kind = if x >= 20 {
                        [3, 4, 0][patch % 3]
                    } else {
                        [0, 1, 2, 6, 7, 8, 2, 0][patch % 8]
                    };
                    *word = TREES[kind].base | 48 | (patch as u16 & 7);
                } else if patch < 73 {
                    *word = DECOR[patch % DECOR.len()].base;
                }
            }
        }
        for (i, (x, y)) in [
            (11, 14),
            (14, 13),
            (17, 14),
            (20, 13),
            (21, 17),
            (19, 20),
            (11, 19),
            (15, 18),
            (18, 17),
        ]
        .into_iter()
        .enumerate()
        {
            words[y * 32 + x] = TREES[i].base | 48 | (i as u16 & 7);
        }
        for (i, (x, y)) in [
            (12, 16),
            (15, 15),
            (16, 20),
            (13, 19),
            (19, 16),
            (10, 17),
            (13, 12),
            (17, 19),
            (20, 18),
            (22, 15),
            (11, 12),
            (16, 12),
            (12, 20),
            (19, 12),
            (21, 21),
            (9, 14),
            (22, 19),
            (14, 21),
            (13, 17),
            (16, 16),
            (18, 13),
        ]
        .into_iter()
        .enumerate()
        {
            words[y * 32 + x] = DECOR[i].base;
        }
    }
    let mut bytes = b"WORLD_V1.0".to_vec();
    bytes.resize(2342, 0);
    bytes.extend(10001u16.to_le_bytes());
    let rect = [0, 0, 0, 0, 32, 0, 32, 0];
    bytes.extend(rect);
    for layer in 0..14 {
        bytes.extend(10000u16.to_le_bytes());
        bytes.extend(rect);
        bytes.extend([1, 0, 0, 4, 0, 0]);
        for (i, &word) in words.iter().enumerate() {
            bytes.push(match layer {
                0 => 10,
                1 | 2 => {
                    if mixed && ((i / 32 + i % 32 / 3) % 9 < 2) {
                        15
                    } else {
                        8
                    }
                }
                4 => word as u8,
                5 => (word >> 8) as u8,
                9 => 7,
                12 if mixed => 54 + ((i % 32 * 3 + i / 32 * 5) % 21) as u8,
                12 => 64,
                _ => 0,
            });
        }
    }
    bytes.push(255);
    Map::decode(&bytes).unwrap()
}

fn setup<'a>(map: &'a mut Map, rules: &'a WorldRules, stock: GoldStart, farm: bool) -> Replay<'a> {
    let mut run = Replay::with_hq(&mut map.world, rules, CENTER, stock, 1234).unwrap();
    let mut at = CENTER.adjacent(SouthEast);
    let mut tick = 1;
    let mut schedule = |command| {
        run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
        tick += 1;
    };
    let sites: &[_] = if farm {
        &[BuildingKind::Farm]
    } else {
        &[BuildingKind::Forester, BuildingKind::Woodcutter]
    };
    for &kind in sites {
        schedule(Command::BeginLand { player: 0, at });
        for _ in 0..3 {
            schedule(Command::Build {
                player: 0,
                edit: Edit::Step(East),
            });
            at = at.adjacent(East);
        }
        schedule(Command::Build {
            player: 0,
            edit: Edit::Finish,
        });
        schedule(Command::Found {
            player: 0,
            at: at.adjacent(NorthWest),
            kind,
        });
    }
    run
}

// Locate the first real harvest on an empty meadow. Replay the same commands
// with that node centred. Never insert an object to cue a worker.
fn harvest(mut run: Replay, farm: bool) -> (Node, u64) {
    for tick in 1..=24000 {
        for cmd in run.step() {
            assert!(
                matches!(cmd.outcome, Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))),
                "{cmd:?}"
            );
        }
        if tick % 8 != 0 {
            continue;
        }
        let q = run.network().queries();
        for y in 0..32 {
            for x in 0..32 {
                let at = Node { x, y };
                if matches!(q.object(at) & 0xfc7f, 0xd41f | 0xd424 | 0xd429) {
                    eprintln!("farm={farm} target={at:?} harvest by tick {tick}");
                    return (at, tick);
                }
            }
        }
    }
    panic!("worker did not harvest");
}

fn frame(pixels: &[u32]) {
    let mut raw = Vec::with_capacity(pixels.len() * 3);
    for p in pixels {
        raw.extend(&p.to_be_bytes()[1..]);
    }
    io::stdout().write_all(&raw).unwrap();
}

fn record(root: &Path, gfx: &Graphics, farm: bool) {
    let rules = gfx.rules();
    let stock = GoldStart::load(root, Stock::Normal).unwrap();
    let (at, end) = harvest(setup(&mut meadow(false), rules, stock.clone(), farm), farm);
    let mut map = meadow(false);
    let mut run = setup(&mut map, rules, stock, farm);
    let mut scene = Renderer::with_resolution(run.world(), gfx, SIZE);
    let cam = Camera::at(run.world(), at)
        .with_resolution(SIZE)
        .with_zoom(Zoom::ALL[5]);
    let flags = FlagSprites::load(root, 0).unwrap();
    let workers = Workers::load(root, gfx, &flags).unwrap();
    let mut last = 0;
    let mut index = 0;
    let mut first = None;
    // Locate the planting tick too, retaining the approach to the site.
    let mut copy = meadow(false);
    let mut scout = setup(
        &mut copy,
        rules,
        GoldStart::load(root, Stock::Normal).unwrap(),
        farm,
    );
    for tick in 1..end {
        scout.step();
        if scout.network().queries().object(at) != 0 {
            first = Some(tick);
            break;
        }
    }
    let start = first.unwrap();
    for tick in 1..=end + 85 {
        run.step();
        let obj = run.network().queries().object(at);
        let change = obj != last;
        if change {
            eprintln!("frame {index} tick {tick} word {obj:#06x}");
            last = obj;
        }
        if tick + 74 < start {
            continue;
        }
        // Compress long waits, display every authoritative transition.
        let close = tick < start + 26 || tick + 104 > end;
        if !close && !change && tick % 16 != 0 {
            continue;
        }
        for sub in 0..if close { 2 } else { 1 } {
            scene.motion_substep(sub * 8);
            scene.ambient_time(Duration::from_micros(index * 62500));
            frame(scene.draw_settlement(cam, 0, &run, &flags, &workers));
            index += 1;
        }
    }
}

fn main() {
    let root = std::path::PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mode = env::args()
        .nth(1)
        .expect("mixed, forest, palms, forestry, harvest or bench");
    if mode == "registry" {
        for p in TREES
            .into_iter()
            .chain(DECOR.iter().copied())
            .chain(FIELDS)
            .chain(FADING)
        {
            println!("{},{:04X},{:?}", p.name, p.base, p.group);
        }
        return;
    }
    let dir = env::var_os("S2_PACK").unwrap_or_else(|| "visuals/cozy".into());
    let visuals = Visuals::load(VisualProfile::Cozy, Path::new(&dir)).unwrap();
    let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&visuals);
    if matches!(mode.as_str(), "forestry" | "harvest") {
        return record(&root, &gfx, mode == "harvest");
    }
    let (map, at) = match mode.as_str() {
        "mixed" => (meadow(true), CENTER),
        "forest" | "bench" | "palms" => (
            Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap(),
            if mode == "palms" {
                Node { x: 45, y: 99 }
            } else {
                Node { x: 91, y: 54 }
            },
        ),
        _ => panic!("unknown scene"),
    };
    let mut scene = Renderer::with_resolution(&map.world, &gfx, SIZE);
    let cam = Camera::at(&map.world, at).with_resolution(SIZE);
    let report = env::var_os("S2_REPORT");
    if report.is_some() {
        scene.set_coverage(Coverage::Vegetation, None, None, None);
    }
    let mut times = vec![];
    for i in 0..if mode == "bench" { 256 } else { 136 } {
        scene.ambient_time(Duration::from_micros(i * 62500));
        let timer = Instant::now();
        let pixels = scene.draw(cam, 0, 0);
        if i >= 16 {
            times.push(timer.elapsed().as_micros());
        }
        if mode != "bench" {
            frame(pixels);
        }
    }
    times.sort_unstable();
    eprintln!(
        "{mode} n={} median={} us p95={} us",
        times.len(),
        times[times.len() / 2],
        times[times.len() * 95 / 100]
    );
    if let Some(path) = report {
        scene
            .write_coverage(&mut File::create_new(path).unwrap())
            .unwrap();
    }
}
