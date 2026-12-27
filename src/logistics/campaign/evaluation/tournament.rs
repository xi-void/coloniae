use super::*;
use crate::{
    assets::Map,
    sim::replay::{
        save::{Save, Scenario},
        Command, Stamp,
    },
    world::Ground,
};
use bincode::Options;
use report::{Clock, Report};
use std::{
    env, fs,
    io::{Read, Write},
    path::Path,
    time::Instant,
};

const RING: &str = "DATA/MAPS4/KARTE01.WLD";

fn setting(key: &str, fallback: &str) -> String {
    env::var(key).unwrap_or_else(|_| fallback.into())
}

// Only geometry and initial conditions differ. Every scenario uses the
// installed economy scripts, inventory and leader records.
fn synthetic(case: &str, spec: &mut Mission) -> (World, WorldRules) {
    let mut world = World::new(64, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Mountain1;
    rules.grounds[2] = Ground::Water;
    let split = case == "archipelago";
    for (i, actor) in spec.actors.iter_mut().enumerate() {
        actor.hq = Some(Node {
            x: if split { 16 + 32 * i as i32 } else { 32 },
            y: 24,
        });
    }
    spec.world_map = format!("{case}.WLD");
    for y in 0..48 {
        for x in 0..64 {
            let at = Node { x, y };
            let island = usize::from(split && x >= 32);
            let radius = territory::distance(&world, at, spec.actors[island].hq.unwrap());
            let i = (64 * y + x) as usize;
            if split && radius < 12 {
                world.plane_mut(Layer::Continent)[i] = island as u8 + 1;
            }
            if case == "cramped" && radius >= 6 || split && radius >= 12 {
                for layer in [Layer::Lower, Layer::Right] {
                    world.plane_mut(layer)[i] = 2;
                }
            } else if case == "granite" && radius >= 7 {
                for layer in [Layer::Lower, Layer::Right] {
                    world.plane_mut(layer)[i] = 1;
                }
                world.plane_mut(Layer::Resources)[i] = 0x5f;
                if x % 2 == 0 {
                    world.plane_mut(Layer::ObjectHigh)[i] = 0xcc;
                    world.plane_mut(Layer::ObjectLow)[i] = 5;
                }
            } else if case != "scarce" {
                world.plane_mut(Layer::Resources)[i] = 0x27;
                if (4..=9).contains(&radius) && (x + 3 * y) % 5 == 0 {
                    let obj: u16 = if (x + y) % 4 == 0 { 0xcc04 } else { 0xc430 };
                    world.plane_mut(Layer::ObjectHigh)[i] = (obj >> 8) as u8;
                    world.plane_mut(Layer::ObjectLow)[i] = obj as u8;
                }
            }
        }
    }
    (world, rules)
}

fn scenario(root: &Path, case: &str) -> (World, WorldRules, Mission) {
    let load = |spec: Mission| {
        let map = Map::load(&root.join(spec.path())).unwrap();
        (map.world, WorldRules::load(root).unwrap(), spec)
    };
    if let Some(chapter) = case.strip_prefix("roman") {
        return load(Mission::load(root, chapter.parse().unwrap()).unwrap());
    }
    if let Some(chapter) = case.strip_prefix("world") {
        return load(Mission::world(root, chapter.parse().unwrap()).unwrap());
    }
    let custom = setting("S2_AI_MAP", RING);
    let (map, cast, teams, stock) = match case {
        "solo" => (RING, "0", "A", Stock::Normal),
        "duel" => ("DATA/MAPS3/AKARTE01.WLD", "03", "AB", Stock::Normal),
        "ffa" => (RING, "0369", "ABCD", Stock::High),
        "teams" => (RING, "0369", "AABB", Stock::High),
        "coop" => (RING, "0369", "AAAA", Stock::High),
        "islands" => ("DATA/MAPS3/AKARTE04.WLD", "0369", "ABCD", Stock::Normal),
        "alpine" => ("DATA/MAPS3/AKARTE07.WLD", "036", "ABC", Stock::Normal),
        "archipelago" => (RING, "03", "AB", Stock::Normal),
        "rich" | "scarce" | "cramped" | "granite" => (RING, "0", "A", Stock::Normal),
        "custom" => (custom.as_str(), "0369", "ABCD", Stock::Normal),
        _ => panic!("unknown case {case}"),
    };
    let (cast, teams, stock) = if case == "custom" {
        (
            setting("S2_AI_CAST", cast),
            setting("S2_AI_TEAMS", teams),
            match setting("S2_AI_STOCK", "normal").as_str() {
                "low" => Stock::Low,
                "normal" => Stock::Normal,
                "high" => Stock::High,
                _ => panic!("invalid stock"),
            },
        )
    } else {
        (cast.into(), teams.into(), stock)
    };
    assert!((1..=7).contains(&cast.len()) && teams.len() == cast.len() && teams.is_ascii());
    let mut config = FreeConfig::default();
    config.active = (1 << cast.len()) - 1;
    config.explore = false;
    config.stock = stock;
    for (slot, ch) in cast.chars().enumerate() {
        config.leaders[slot] = ch.to_digit(12).expect("cast must be 0..9,a,b") as u8;
    }
    let mut spec = config.mission(root, map).unwrap();
    // A fixed team is a scenario input. No right to secede in the test
    // scenario, regardless of nation or ownership of the first slot.
    for (i, actor) in spec.actors.iter_mut().enumerate() {
        for (j, label) in teams.bytes().enumerate() {
            if i != j && teams.as_bytes()[i] == label {
                actor.allies |= 1 << j;
            }
        }
    }
    spec.fingerprint ^= crc32fast::hash(teams.as_bytes());
    if matches!(
        case,
        "rich" | "scarce" | "cramped" | "granite" | "archipelago"
    ) {
        let (world, rules) = synthetic(case, &mut spec);
        (world, rules, spec)
    } else {
        load(spec)
    }
}

fn step(run: &mut Replay, pilot: &mut Option<computer::Planner>) {
    let tick = run.simulation().ticks() + 1;
    if run.campaign().unwrap().diary().is_some() {
        run.schedule(
            Stamp { tick, sequence: 0 },
            Command::Campaign(Order::Continue),
        )
        .unwrap();
    }
    run.step();
    if let Some(mind) = pilot.as_mut().filter(|_| tick.is_multiple_of(40)) {
        run.automate_home(|c, net, l, rng| {
            if c.defeated & 1 == 0 {
                if l.depots().next().is_some() {
                    mind.think(net, l, &c.spec, c.spec.actors[0].allies);
                }
                c.free_attacks(net, l, 0, rng);
            }
        });
    }
}

// Private benchmark envelope. Native saves and their compatibility checks
// remain untouched. Host timings restart on resume.
#[derive(Serialize, Deserialize)]
struct Snapshot {
    key: String,
    native: Vec<u8>,
    pilot: Option<computer::Planner>,
    metrics: Vec<Metrics>,
}

fn native(run: &Replay, name: &str) -> Vec<u8> {
    Save::capture(run, name, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap()
}

fn run_case(dir: &Path, root: &Path, case: &str, seed: u32, report: &mut Report) {
    let end: u64 = setting("S2_AI_TICKS", "25000").parse().unwrap();
    let interval: u64 = setting("S2_AI_INTERVAL", "5000").parse().unwrap();
    let checkpoint: u64 = setting("S2_AI_CHECKPOINT", "0").parse().unwrap();
    assert!(end > 0 && interval > 0 && checkpoint <= end);
    let (mut world, rules, mut spec) = scenario(root, case);
    let name = spec.path();
    let nations = spec.benchmark_leaders(root).unwrap();
    let mut pilot = spec.free.map(|_| computer::Planner::default());
    let key = format!("{case},{seed}");
    let setup = format!("{key},{name},{:08x}", spec.fingerprint);
    let mut run = Replay::mission(
        &mut world,
        &rules,
        spec,
        GoldStart::load(root, Stock::Normal).unwrap(),
        seed,
    )
    .unwrap();
    if case == "archipelago" {
        let a = run.logistics().unwrap().depot.position;
        let b = run
            .campaign()
            .unwrap()
            .opponents()
            .next()
            .unwrap()
            .depot
            .position;
        assert!(!run.network().queries().can_approach(a, b));
    }
    let codec = bincode::options().with_limit(64 << 20);
    let filename = format!("{case}-{seed}.bench");
    if let Some(folder) = env::var_os("S2_AI_RESUME") {
        let mut bytes = vec![];
        fs::File::open(Path::new(&folder).join(&filename))
            .unwrap()
            .take((64 << 20) + 1)
            .read_to_end(&mut bytes)
            .unwrap();
        assert!(bytes.len() <= 64 << 20);
        let snap: Snapshot = codec.deserialize(&bytes).unwrap();
        assert_eq!(snap.key, setup);
        assert_eq!(snap.pilot.is_some(), pilot.is_some());
        assert_eq!(snap.metrics.len(), nations.len());
        run = Save::decode(&snap.native).unwrap().resume(&run).unwrap();
        PLAYERS.set(snap.metrics);
        pilot = snap.pilot;
    } else {
        PLAYERS.set((0..nations.len()).map(|_| Metrics::default()).collect());
        observe(&run);
    }
    let start = run.simulation().ticks();
    assert!(start < end);
    let mut clock = Clock::default();
    for tick in start..=end {
        if tick != start {
            let before = Instant::now();
            step(&mut run, &mut pilot);
            let elapsed = before.elapsed().as_nanos();
            clock.steps += 1;
            clock.elapsed += elapsed;
            clock.worst = clock.worst.max(elapsed);
            observe(&run);
        }
        if tick != start && tick != end && tick != checkpoint && !tick.is_multiple_of(interval) {
            continue;
        }
        let data = native(&run, &name);
        let mut crc = crc32fast::Hasher::new();
        crc.update(&data);
        crc.update(&bincode::serialize(&pilot).unwrap());
        report.snapshot(&run, &key, &nations, crc.finalize(), &clock);
        if tick == checkpoint && tick != 0 {
            let restored = Save::decode(&data).unwrap().resume(&run).unwrap();
            assert!(
                restored.checkpoint() == run.checkpoint(),
                "{key} tick {tick}"
            );
            run = restored;
            let snap = Snapshot {
                key: setup.clone(),
                native: data,
                pilot: pilot.clone(),
                metrics: PLAYERS.take(),
            };
            let bytes = codec.serialize(&snap).unwrap();
            fs::File::create_new(dir.join(&filename))
                .unwrap()
                .write_all(&bytes)
                .unwrap();
            PLAYERS.set(snap.metrics);
        }
    }
    PLAYERS.take();
    eprintln!(
        "{key} ticks={start}..{end} step_ms={} worst_us={}",
        clock.elapsed / 1_000_000,
        clock.worst / 1000
    );
}

#[test]
#[ignore = "set S2_AI_DIR to a new output directory and S2_DATA to German Gold"]
fn ai_tournament() {
    let Some(dir) = env::var_os("S2_AI_DIR") else {
        return;
    };
    let root = env::var_os("S2_DATA").expect("set S2_DATA");
    let dir = Path::new(&dir);
    fs::create_dir(dir).unwrap();
    let mut report = Report::new(dir);
    let default_cases = concat!(
        "roman1,roman2,roman3,roman4,roman5,solo,duel,ffa,teams,",
        "islands,alpine,rich,scarce,cramped,granite,archipelago"
    );
    for case in setting("S2_AI_CASES", default_cases).split(',') {
        for seed in setting("S2_AI_SEEDS", "1234").split(',') {
            run_case(
                dir,
                Path::new(&root),
                case,
                seed.parse().unwrap(),
                &mut report,
            );
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn alliance_endurance_and_observation_are_replay_safe() {
    let path = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&path);
    for case in ["coop", "teams"] {
        let (mut w, rules, mut spec) = scenario(root, case);
        spec.benchmark_leaders(root).unwrap();
        let mut run = Replay::mission(
            &mut w,
            &rules,
            spec,
            GoldStart::load(root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let mut mind = Some(computer::Planner::default());
        let mut twin = Save::decode(&native(&run, RING))
            .unwrap()
            .resume(&run)
            .unwrap();
        let mut twin_mind = mind.clone();
        let mut measured: Vec<Metrics> = (0..4).map(|_| Metrics::default()).collect();
        let check = |c: &Campaign| {
            for i in 0..4 {
                for j in 0..4 {
                    assert_eq!(c.allied(i, j), i != j && (case == "coop" || i / 2 == j / 2));
                }
            }
            assert!(c.armies().iter().all(|b| !c.allied(b.attacker, b.defender)));
        };
        for t in 1..=25000 {
            PLAYERS.set(measured);
            step(&mut run, &mut mind);
            observe(&run);
            measured = PLAYERS.take();
            step(&mut twin, &mut twin_mind);
            check(run.campaign().unwrap());
            if t == 12500 {
                twin = Save::decode(&native(&twin, RING))
                    .unwrap()
                    .resume(&twin)
                    .unwrap();
            }
            if t % 5000 == 0 {
                check(twin.campaign().unwrap());
                assert!(run.checkpoint() == twin.checkpoint(), "{case} tick {t}");
                assert_eq!(mind, twin_mind);
            }
        }
        assert!(measured.iter().all(|s| s.build.count > 0 && s.paths > 0));
        if case == "coop" {
            assert!(measured.iter().all(|s| s.attacks == 0));
        }
    }
}
