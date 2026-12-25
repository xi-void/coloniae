//! A fixed timber opening, with or without a second, expanding road network.
use super::*;

fn expansion(run: &mut Replay) {
    // A three-step road every 16 ticks, twice the sustainable launch rate.
    // Use real, ordered commands throughout, including explicitly placed flags.
    let mut at = GATE;
    for i in 0u64..80 {
        let d = East;
        let mut to = at;
        for _ in 0..3 {
            to = run.world().neighbour(to, d);
        }
        let mut issue = |offset: u64, command| {
            run.schedule(
                Stamp {
                    tick: 24 + i * 16 + offset,
                    sequence: 0,
                },
                command,
            )
            .unwrap();
        };
        let build = |edit| Command::Build { player: 0, edit };
        issue(0, build(Edit::Place(to)));
        issue(2, Command::BeginLand { player: 0, at });
        for k in 0..3 {
            issue(4 + 2 * k, build(Edit::Step(d)));
        }
        if i % 10 == 4 {
            issue(
                10,
                Command::Found {
                    player: 0,
                    at: to.adjacent(NorthWest),
                    kind: BuildingKind::Woodcutter,
                },
            );
        }
        at = to;
    }
}

#[derive(Debug, Default)]
struct Opening {
    carrier: u64,
    builder: u64,
    planer: u64,
    boards: u64,
    delivered: u64,
    started: u64,
    completed: u64,
    launches: usize,
    max_gap: u64,
    peak_waiting: usize,
}

fn measure(expand: bool) -> Opening {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(256, 32).unwrap();
    let mill = Node { x: 18, y: 18 };
    let n = mill.adjacent(East);
    world.plane_mut(Layer::Height)[(n.x + n.y * 256) as usize] = 2;
    let mut start = fixture(90, 60);
    start.inventory.wares[Material::Stone as usize] = 30;
    start.inventory.workers[Job::Builder as usize] = 4;
    start.inventory.workers[Job::Leveler as usize] = 1;
    start.inventory.workers[Job::Woodcutter as usize] = 8;
    start.inventory.workers[Job::Carpenter as usize] = 1;
    let (_, l) = Logistics::found(&mut world, &rules, START, start).unwrap();
    let mut world = world.with_fixture_owner(0).unwrap();
    world.plane_mut(Layer::Right).fill(0);
    let mut net = Network::new(&world, &rules);
    assert_eq!(net.depot_entrance(GATE, 0), l.depot.flag);
    let mut run = Replay::prepared(net, l, 1234);
    schedule_timber(&mut run).unwrap();
    if expand {
        expansion(&mut run);
    }
    let mut result = Opening::default();
    let mut previous = None;
    let mut last = 0;
    let mut commands = 0;
    for t in 1..=6000 {
        for event in run.step() {
            assert!(
                matches!(event.outcome, Outcome::Found(Ok(_)) | Outcome::Build(Ok(_))),
                "{event:?}"
            );
            commands += 1;
        }
        assert_eq!(run.simulation().ticks(), t);
        let l = run.logistics().unwrap();
        let first = |v: &mut u64| {
            if *v == 0 {
                *v = t;
            }
        };
        let pending = l.needed.len() + l.works.vacant.len();
        result.peak_waiting = result.peak_waiting.max(pending);
        if let Some(id) = l.depot.gate.filter(|&id| Some(id) != previous) {
            let w = &l.workers[&id];
            match w.duty {
                Duty::Recruit(_) => first(&mut result.carrier),
                Duty::Workplace(_, _) if w.job == Job::Builder => first(&mut result.builder),
                Duty::Workplace(_, _) if w.job == Job::Leveler => first(&mut result.planer),
                Duty::Porter if w.cargo.is_some() => first(&mut result.boards),
                _ => {}
            }
            if t <= 1300 {
                if last != 0 {
                    result.max_gap = result.max_gap.max(t - last);
                }
                last = t;
                result.launches += 1;
            }
        }
        previous = l.depot.gate;
        if l.counts.delivered > 0 {
            first(&mut result.delivered);
        }
        if l.economy().boards_used > 0 {
            first(&mut result.started);
        }
        if l.economy().built > 0 {
            first(&mut result.completed);
        }
        if t == 1300 || t == 6000 {
            println!("expand={expand} tick={t} commands={commands} hired={} waiting_roads={} waiting_jobs={} buildings={} {result:?}",l.next_worker-l.counts.dispatched,l.needed.len(),l.works.vacant.len(),l.economy().built);
            l.validate(run.network(), t).unwrap();
        }
    }
    result
}

#[test]
fn continuous_construction_keeps_the_opening_moving() {
    let quiet = measure(false);
    let active = measure(true);
    assert_eq!(quiet.carrier, active.carrier);
    assert_eq!(active.carrier, 15);
    assert_eq!(active.builder, quiet.builder);
    assert_eq!(active.boards, quiet.boards);
    assert_eq!(active.delivered, quiet.delivered);
    assert_eq!(active.started, quiet.started);
    assert_eq!(active.completed, quiet.completed);
    assert!((1..=300).contains(&active.planer));
    assert!((1..1300).contains(&active.completed));
    assert_eq!(active.max_gap, 32);
    assert!(active.peak_waiting > quiet.peak_waiting);
}

#[test]
fn later_boards_cannot_keep_stone_from_an_assigned_site() {
    let (mut w, r) = flat();
    let mut stock = fixture(6, 4);
    stock.inventory.wares[Material::Stone as usize] = 2;
    stock.inventory.workers[Job::Builder as usize] = 2;
    let (mut net, mut l) = Logistics::found(&mut w, &r, START, stock).unwrap();
    let mut targets = Vec::new();
    for (d, kind) in [
        (East, BuildingKind::Sawmill),
        (West, BuildingKind::Woodcutter),
    ] {
        let mut gate = GATE;
        l.edit(&mut net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..4 {
            l.edit(&mut net, 0, Edit::Step(d)).unwrap();
            gate = gate.adjacent(d);
        }
        l.edit(&mut net, 0, Edit::Finish).unwrap();
        targets.push(
            l.found_site(&mut net, 0, gate.adjacent(NorthWest), kind)
                .unwrap(),
        );
    }
    let mut run = Replay::prepared(net, l, 1234);
    let mut departed = Vec::new();
    let mut previous = None;
    for _ in 0..800 {
        run.step();
        let l = run.logistics().unwrap();
        if let Some(id) = l.depot.gate.filter(|&id| Some(id) != previous) {
            if let Some(cargo) = l.workers[&id].cargo {
                let v = &l.wares[&cargo];
                departed.push((v.target, v.material));
            }
        }
        previous = l.depot.gate;
    }
    use Material::{Board, Stone};
    let (a, b) = (targets[0], targets[1]);
    assert_eq!(
        departed,
        [
            (a, Board),
            (a, Board),
            (a, Stone),
            (a, Stone),
            (b, Board),
            (b, Board)
        ]
    );
}
