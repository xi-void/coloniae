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
    if case == "flat" {
        world.plane_mut(Layer::Light).fill(64);
    }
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
            } else if !matches!(case, "flat" | "scarce") {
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
        "solo" | "lastaxe" | "depleted" | "retool" => (RING, "0", "A", Stock::Normal),
        "duel" => ("DATA/MAPS3/AKARTE01.WLD", "03", "AB", Stock::Normal),
        "ffa" => (RING, "0369", "ABCD", Stock::High),
        "teams" => (RING, "0369", "AABB", Stock::High),
        "coop" => (RING, "0369", "AAAA", Stock::High),
        "islands" => ("DATA/MAPS3/AKARTE04.WLD", "0369", "ABCD", Stock::Normal),
        "alpine" => ("DATA/MAPS3/AKARTE07.WLD", "036", "ABC", Stock::Normal),
        "archipelago" => (RING, "03", "AB", Stock::Normal),
        "flat" | "rich" | "scarce" | "cramped" | "granite" => (RING, "0", "A", Stock::Normal),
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
    config.explore = setting("S2_AI_EXPLORE", "0") == "1";
    config.stock = stock;
    for (slot, ch) in cast.chars().enumerate() {
        config.leaders[slot] = ch.to_digit(12).expect("cast must be 0..9,a,b") as u8;
    }
    let mut spec = config.mission(root, map).unwrap();
    if case == "flat" {
        // Equal finite construction stock for two dozen medium workshops.
        let stock = &mut spec.actors[0].stock;
        stock.wares[Material::Board as usize] = 48;
        stock.wares[Material::Stone as usize] = 48;
    }
    // Same opening as solo, changing only the initial inventory. No
    // buildings, resource deposits, orders or later grants are scripted.
    if matches!(case, "lastaxe" | "depleted" | "retool") {
        let stock = &mut spec.actors[0].stock;
        stock.workers[Job::Woodcutter as usize] = 0;
        stock.wares[Material::Axe as usize] = 1;
        if case != "lastaxe" {
            for m in Material::TOOLS {
                stock.wares[m as usize] = 0;
            }
            // Normal stock has ore and coal, but no founder. Keep one
            // crucible in the recoverable variant to start smelting.
            stock.wares[Material::Crucible as usize] = u16::from(case == "retool");
            for job in [Job::Carpenter, Job::Stonemason, Job::Miner, Job::Armorer] {
                stock.workers[job as usize] = 0;
            }
        }
        spec.fingerprint ^= crc32fast::hash(case.as_bytes());
    }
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
        "flat" | "rich" | "scarce" | "cramped" | "granite" | "archipelago"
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
    let built = run.logistics().unwrap().works.stats.built;
    run.step();
    if pilot.is_some() && built != run.logistics().unwrap().works.stats.built {
        run.automate_home(|_, _, l, _| computer::Planner::completed(l));
    }
    if let Some(mind) = pilot.as_mut().filter(|_| tick.is_multiple_of(40)) {
        run.automate_home(|c, net, l, rng| {
            if c.defeated & 1 == 0 {
                if l.depots().next().is_some() {
                    let allies = (1..7)
                        .filter(|&p| c.allied(0, p))
                        .fold(0, |mask, p| mask | (1 << p));
                    if mind.due(tick) {
                        let front = c.opposition(net, l, 0);
                        mind.review(net, l, c.posts(), allies, &c.domain.captured, front);
                    } else {
                        computer::follow_tools(l);
                    }
                    // The test pilot acts after Campaign::advance. Publish a new
                    // foundation before a checkpoint, as for any other seat.
                    c.sync_occupancy(net, l);
                }
                // In campaign probes the home economy develops normally,
                // but never initiates a sortie or changes a promise.
                if c.is_free() {
                    c.plan_attack(net, l, 0, rng);
                }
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
    let develop_home = spec.free.is_some() || setting("S2_AI_SETTLE_HOME", "0") == "1";
    let mut pilot = develop_home.then(computer::Planner::default);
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
        let c = run.campaign().unwrap();
        for j in 0..nations.len() {
            record(j as u8, |s| s.last_fallen = c.casualties(j));
        }
        pilot = snap.pilot;
    } else {
        PLAYERS.set((0..nations.len()).map(|_| Metrics::default()).collect());
        observe(&run);
    }
    if case == "flat" {
        pilot.as_mut().unwrap().workshop_drill = true;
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
        if tick != 0
            && (tick == 25_000 || tick.is_multiple_of(100_000))
            && develop_home
            && setting("S2_AI_SCREENSHOTS", "0") == "1"
        {
            screenshot(
                &run,
                root,
                &name,
                &dir.join(format!("{case}-{seed}-{tick}.png")),
            );
        }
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
fn retooling_supplies_its_own_miners() {
    let path = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&path);
    for (case, seed) in [
        ("depleted", 1234),
        ("retool", 1234),
        ("retool", 8675309),
        ("retool", 42),
    ] {
        let (mut w, rules, mut spec) = scenario(root, case);
        spec.benchmark_leaders(root).unwrap();
        let mut run = Replay::mission(
            &mut w,
            &rules,
            spec,
            GoldStart::load(root, Stock::Normal).unwrap(),
            seed,
        )
        .unwrap();
        let mut pilot = Some(computer::Planner::default());
        let initial_ore = run.logistics().unwrap().depot.stock.wares[Material::Ore as usize];
        for _ in 0..100_000 {
            step(&mut run, &mut pilot);
        }
        let l = run.logistics().unwrap();
        let s = l.production_stats();
        let made = |m: Material| s.produced[m as usize];
        if case == "retool" {
            assert!(made(Material::Iron) > u64::from(initial_ore));
            // With seed 8675309 the armory used to take every bar
            // while a quarry waited through the last coal delivery.
            assert!(l.buildings().all(|b| {
                b.stage != Stage::Ready
                    || b.exhausted
                    || b.job().tool() != Some(Material::Pickaxe)
                    || b.assigned.is_some()
            }));
            for m in [
                Material::Ore,
                Material::Coal,
                Material::Board,
                Material::Sword,
                Material::Shield,
            ] {
                assert!(made(m) > 0, "{m:?}");
            }
            for m in [
                Material::Pickaxe,
                Material::Axe,
                Material::Saw,
                Material::Hammer,
            ] {
                assert!(made(m) > 0 && s.equipped[m as usize] > 0, "{m:?}");
            }
        } else {
            assert_eq!(made(Material::Iron), 0);
            assert_eq!(s.tools, 0);
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn last_axe_keeps_expanding() {
    let path = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&path);
    let (mut w, rules, mut spec) = scenario(root, "lastaxe");
    spec.benchmark_leaders(root).unwrap();
    let mut run = Replay::mission(
        &mut w,
        &rules,
        spec,
        GoldStart::load(root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut pilot = Some(computer::Planner::default());
    let weights = |l: &Logistics| {
        [BuildingKind::Armory, BuildingKind::Metalworks].map(|k| {
            l.priorities()
                .get(Priority::Input(k, Material::Iron))
                .unwrap()
        })
    };
    let opening = weights(run.logistics().unwrap());
    let mut prior = [0; 5];
    for interval in [50_000, 50_000, 200_000] {
        for _ in 0..interval {
            step(&mut run, &mut pilot);
        }
        let l = run.logistics().unwrap();
        let s = l.production_stats();
        let made = |m: Material| s.produced[m as usize];
        // The last cutter used to be waiting for his axe at 50k.
        assert!(made(Material::Axe) >= 5);
        assert_eq!(made(Material::Axe) + 1, s.equipped[Material::Axe as usize]);
        assert_eq!(weights(l), opening);
        let current = [
            made(Material::Board),
            made(Material::Iron),
            made(Material::Sword),
            made(Material::Shield),
            u64::from(l.depot.land),
        ];
        assert!(current.iter().zip(prior).all(|(&now, then)| now > then));
        prior = current;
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

#[test]
#[ignore = "requires German Gold campaign and economy files"]
fn roman_x_first_quarry_cuts_and_delivers_known_stone() {
    let root = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&root);
    let (mut w, rules, spec) = scenario(root, "roman10");
    let mut run = Replay::mission(
        &mut w,
        &rules,
        spec,
        GoldStart::load(root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut log = DecisionLog::new(3);
    let mut first = None;
    let mut pilot = None;
    log.observing(|| {
        for tick in 1..=100_000 {
            step(&mut run, &mut pilot);
            let c = run.campaign().unwrap();
            assert!(c.allied(1, 0) && c.allied(1, 2) && c.allied(2, 1));
            if first.is_some() {
                continue;
            }
            let r = &c.rivals[0];
            let Some(b) = r
                .economy
                .buildings()
                .find(|b| b.kind == BuildingKind::Quarry)
            else {
                continue;
            };
            assert_ne!(b.stage, Stage::Ready);
            let net = Network {
                base: run.network().base,
                state: r.topology.clone(),
            };
            let at = b.position;
            let gate = net.flag(b.flag).unwrap().position;
            assert_eq!(net.queries().owner(at), Some(1));
            assert_eq!(net.queries().owner(gate), Some(1));
            let world = run.world();
            let available = fields::nearby(world, at, 8)
                .filter(|&n| {
                    world.get(Layer::Continent, n) == world.get(Layer::Continent, at)
                        && fields::stone(net.queries().object(n))
                })
                .take(2)
                .any(|n| {
                    c.domain.origins.iter().any(|(&origin, &(side, radius))| {
                        side == 1 && territory::distance(world, origin, n) <= i32::from(radius) + 2
                    }) && forestry::trail(&net, gate, n).is_some()
                });
            assert!(available, "first quarry at {at:?} on tick {tick}");
            first = Some(at);
        }
    });
    let at = first.expect("no quarry foundation");
    let c = run.campaign().unwrap();
    let l = &c.rivals[0].economy;
    assert!(l.production_stats().quarried > 0);
    let mut cuts = BTreeMap::new();
    let mut delivered = 0;
    let mut civilian_inside = 0;
    let mut military = 0;
    for stats in &log.0[1..] {
        assert!(stats.build.peak > 0 && stats.build.peak <= computer::MAX_VISITS);
        for event in &stats.events {
            let parts: Vec<_> = event.split(',').collect();
            let action = parts[2];
            if !(action.starts_with("found_") || action.starts_with("stone_")) {
                continue;
            }
            let n = Node {
                x: parts[3].parse().unwrap(),
                y: parts[4].parse().unwrap(),
            };
            if let Some(name) = action.strip_prefix("found_") {
                let inside = c.spec.barriers.iter().any(|zone| zone.contains(n));
                if matches!(name, "Barracks" | "Guardhouse" | "Watchtower" | "Fortress") {
                    assert!(!inside, "{event}");
                    military += 1;
                } else if inside {
                    civilian_inside += 1;
                }
            } else if parts[1] == "1" && n == at {
                let tick = parts[0].parse::<u64>().unwrap();
                let id = parts[5];
                if action == "stone_cut" {
                    assert!(cuts.insert(id, tick).is_none());
                } else {
                    assert_eq!(action, "stone_received");
                    assert!(cuts.remove(id).is_some_and(|t| t < tick));
                    delivered += 1;
                }
            }
        }
    }
    assert!(military > 0 && civilian_inside > 0 && delivered > 0);
    eprintln!("first quarry {at:?}, {delivered} matched receipts, {military} military orders, {civilian_inside} civilians inside");
}

#[test]
#[ignore = "requires German Gold economy files"]
fn workable_timber_control_saws_fresh_logs_on_all_seeds() {
    let root = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&root);
    for seed in [1234, 42, 8675309] {
        let (mut w, rules, mut spec) = scenario(root, "rich");
        spec.benchmark_leaders(root).unwrap();
        let mut run = Replay::mission(
            &mut w,
            &rules,
            spec,
            GoldStart::load(root, Stock::Normal).unwrap(),
            seed,
        )
        .unwrap();
        let mut pilot = Some(computer::Planner::default());
        for _ in 0..25_000 {
            step(&mut run, &mut pilot);
        }
        let count = run.logistics().unwrap().economy().fresh_sawn;
        assert!(count > 0, "seed {seed}");
        eprintln!("rich seed {seed} sawed {count} fresh boards");
    }
}

/// A normal Free Play base, with no benchmark roster or fingerprint edits.
fn der_ring(seed: u32, mut finished: impl FnMut(u64, &Replay) -> bool) {
    let root = std::path::PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join(RING)).unwrap();
    let mut config = FreeConfig::default();
    config.active = 1;
    config.explore = false;
    let spec = config.mission(&root, RING).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        seed,
    )
    .unwrap();
    let mut mind = computer::Planner::default();
    for t in 1..=250_000 {
        run.step();
        if t % 40 != 0 {
            continue;
        }
        run.automate_home(|c, net, l, _| {
            mind.think(net, l, c.posts(), 0);
            c.sync_occupancy(net, l);
        });
        if finished(t, &run) {
            return;
        }
    }
    let l = run.logistics().unwrap();
    panic!(
        "Der Ring seed {seed} missed a checkpoint, output {:?}, recruits {}",
        l.production_stats().produced,
        l.counts().trained
    );
}

/// Optional private native snapshots for manual inspection under --load.
#[test]
#[ignore = "requires German Gold game files"]
fn academy_on_der_ring() {
    // Retain the original capture controls alongside the competition replay.
    let seed = if cfg!(feature = "forest-wildlife") {
        42
    } else {
        1234
    };
    let mut captured = [false; 3];
    der_ring(seed, |t, run| {
        let l = run.logistics().unwrap();
        let Some(b) = l.buildings().find(|b| b.kind == BuildingKind::Academy) else {
            return false;
        };
        let (here, _) = l.trainees(b.flag);
        let phases = [
            b.stage == Stage::Construction && (40..75).contains(&b.progress()),
            here.iter().sum::<u8>() == ACADEMY_CAPACITY && b.stock[Material::Coin as usize] > 0,
            l.workers()
                .any(|w| w.job == Job::General && w.duty == Duty::Returning),
        ];
        for i in 0..3 {
            if captured[i] || !phases[i] {
                continue;
            }
            captured[i] = true;
            let name = ["site", "training", "graduate"][i];
            eprintln!(
                "{name} tick {t} HQ {:?} academy {:?} inside {here:?}",
                l.depot.position, b.position
            );
            let data = native(run, RING);
            let saved = Save::decode(&data).unwrap();
            assert!(saved.resume(run).unwrap().checkpoint() == run.checkpoint());
            if let Some(folder) = env::var_os("S2_ACADEMY_CAPTURE") {
                fs::File::create_new(Path::new(&folder).join(format!("{name}.s2rs")))
                    .unwrap()
                    .write_all(&data)
                    .unwrap();
            }
        }
        captured == [true; 3]
    });
}

#[test]
#[ignore = "requires German Gold game files"]
fn academy_on_der_ring_coin_competition() {
    // The old wildlife replay gave all 23 coins to posts and left twelve
    // privates waiting. Exercise the same start in both configurations.
    let mut log = DecisionLog::new(1);
    let mut checked = [false; 2];
    let mut school = None;
    let coin = Material::Coin as usize;
    log.observing(|| {
        der_ring(1234, |t, run| {
            let l = run.logistics().unwrap();
            let Some(b) = l.buildings().find(|b| b.kind == BuildingKind::Academy) else {
                return false;
            };
            assert_eq!(*school.get_or_insert(b.position), b.position);
            let phases = [
                b.stage == Stage::Construction && (40..75).contains(&b.progress()),
                l.trainees(b.flag).0.iter().sum::<u8>() == ACADEMY_CAPACITY,
            ];
            for (done, reached) in checked.iter_mut().zip(phases) {
                if reached && !*done {
                    let saved = Save::decode(&native(run, RING)).unwrap();
                    assert!(saved.resume(run).unwrap().checkpoint() == run.checkpoint());
                    *done = true;
                }
            }
            if t != 250_000 {
                return false;
            }
            let p = l.production_stats();
            assert_eq!(
                p.produced[coin],
                p.used[coin] + u64::from(run.overview().wares[coin]) + l.demolition_losses()[coin]
            );
            eprintln!(
                "Der Ring minted {}, spent {}",
                p.produced[coin], p.used[coin]
            );
            true
        });
    });
    assert_eq!(checked, [true; 2]);
    let at = school.unwrap();
    let receipt = format!(",coin_received,{},{},", at.x, at.y);
    let pass = format!(",academy_pass,{},{},", at.x, at.y);
    let (mut delivered, mut spent, mut graduates) = (0, 0, 0);
    for event in &log.0[0].events {
        if event.contains(&receipt) {
            delivered += 1;
        } else if let Some((_, ranks)) = event.split_once(&pass) {
            spent += 1;
            assert!(spent <= delivered, "{event}");
            if ranks.parse::<u8>().unwrap() & 8 != 0 {
                graduates += 1;
            }
        }
    }
    eprintln!("Academy received {delivered}, spent {spent}, graduated {graduates}");
    assert!(graduates > 0);
}

// Native renderer, fixed HQ camera and palette phase. Only for installed
// maps with the benchmark home pilot. Keep private captures beside the CSVs.
fn screenshot(run: &Replay, root: &Path, name: &str, path: &Path) {
    use crate::{
        assets::{FlagSprites, Graphics, InterfaceArt, Workers},
        render::{Camera, Interface, Renderer, Resolution},
    };
    // Synthetic meadow has no map file. Use the same landscape art as
    // Der Ring while drawing the actual synthetic world and settlement.
    let map = if root.join(name).is_file() {
        name
    } else {
        RING
    };
    let set = Map::load(&root.join(map)).unwrap().set;
    let gfx = Graphics::load(root, set).unwrap();
    let flags = FlagSprites::load(root, set).unwrap();
    let workers = Workers::load(root, &gfx, &flags).unwrap();
    let size = Resolution::full_hd_fixture();
    let ui = Interface::with_resolution(InterfaceArt::load(root, &gfx).unwrap(), size);
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    let camera =
        Camera::at(run.world(), run.logistics().unwrap().depot.position).with_resolution(size);
    let pixels = scene.draw_play(camera, 0, run, &flags, &workers, &ui);
    let rgb: Vec<_> = pixels
        .iter()
        .flat_map(|c| {
            let [_, r, g, b] = c.to_be_bytes();
            [r, g, b]
        })
        .collect();
    let (w, h) = size.size();
    let mut png = png::Encoder::new(fs::File::create_new(path).unwrap(), w as u32, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().unwrap().write_image_data(&rgb).unwrap();
}

#[test]
fn construction_orders_connect_the_gate_before_founding_a_workshop() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        l.depot.stock.workers[HELPER] = 20;
        l.depot.stock.wares[Material::Board as usize] = 10;
        l.depot.stock.wares[Material::Stone as usize] = 10;
        let mut mind = computer::Planner::default();
        mind.workshop_drill = true;
        PLAYERS.set(vec![Metrics::default()]);
        mind.think(net, l, &Posts::default(), 0);
        let trace = PLAYERS.take();
        let events: Vec<_> = trace[0]
            .events
            .iter()
            .map(|line| line.split(',').nth(2).unwrap())
            .collect();
        assert_eq!(events, ["grid_leg", "connected_gate", "found_Mill"]);
        let mill = l.buildings().next().unwrap();
        assert_eq!(
            net.flag_at(
                net.base
                    .world
                    .neighbour(mill.position, Direction::SouthEast)
            ),
            Some(mill.flag)
        );
        assert_eq!(
            net.walk_component(mill.flag),
            net.walk_component(l.depot.flag)
        );
        assert_eq!(net.counts(), (2, 1));
        assert_eq!(l.needed.len(), 1);
    });
}

#[test]
#[ignore = "requires German Gold game files"]
fn flat_industry_forms_interconnected_rows() {
    let path = env::var_os("S2_DATA").unwrap();
    let root = Path::new(&path);
    let (mut w, rules, mut spec) = scenario(root, "flat");
    spec.benchmark_leaders(root).unwrap();
    let mut run = Replay::mission(
        &mut w,
        &rules,
        spec,
        GoldStart::load(root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut pilot = Some(computer::Planner::default());
    pilot.as_mut().unwrap().workshop_drill = true;
    for _ in 0..25000 {
        step(&mut run, &mut pilot);
    }
    let net = run.network();
    let l = run.logistics().unwrap();
    assert_eq!(
        l.buildings().filter(|b| b.stage == Stage::Ready).count(),
        24
    );
    let h = net.flag(l.depot.flag).unwrap().position;
    for (_, n) in net.junctions() {
        let dy = n.y - h.y;
        assert_eq!(dy % 2, 0);
        assert_eq!((n.x - h.x + dy / 2) % 2, 0);
    }
    assert!(net.segments().all(|(r, s)| s.kind == Kind::Land
        && l.load.staffed(r)
        && s.steps.len() == 2
        && s.steps[0] == s.steps[1]
        && !matches!(s.steps[0], Direction::NorthWest | Direction::SouthEast)));
    let (flags, roads) = net.counts();
    assert!(roads + 1 >= flags + 12);
    assert!(
        net.junctions()
            .filter(|&(f, _)| net.flag(f).unwrap().exits.iter().flatten().count() == 4)
            .count()
            >= 6
    );
}
