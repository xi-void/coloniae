use super::*;
use crate::{
    sim::replay::{
        save::{Save, Scenario},
        Command, Outcome, Replay, Stamp,
    },
    world::{Ground, Terrain},
};
const HQ: Node = Node { x: 16, y: 16 };
const END: Node = Node { x: 20, y: 17 };

fn setup<'a>(world: &'a mut World, rules: &'a WorldRules, inventory: Inventory) -> Replay<'a> {
    let stock = GoldStart {
        priorities: Priorities::new([10; 12], [70; 32], [0; 31]),
        scripts: crate::assets::Scripts::fixture().into(),
        inventory,
        speeds: [[8; 4], [16; 4], [20; 4]],
    };
    let (mut n, mut l) = Logistics::found(world, rules, HQ, stock).unwrap();
    l.edit(&mut n, 0, Edit::Begin(l.depot.flag, Kind::Land))
        .unwrap();
    for _ in 0..4 {
        l.edit(&mut n, 0, Edit::Step(Direction::East)).unwrap();
    }
    l.edit(&mut n, 0, Edit::Finish).unwrap();
    assert!(n.flag_at(END).is_some());
    Replay::prepared(n, l, 123)
}

fn send(run: &mut Replay, command: Command) -> Outcome {
    run.schedule(
        Stamp {
            tick: run.simulation().ticks() + 1,
            sequence: 0,
        },
        command,
    )
    .unwrap();
    run.step()[0].outcome
}

fn resume<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = Save::capture(run, "TEST.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut resumed = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(resumed.checkpoint() == run.checkpoint());
    // Exercise canonical serialization of a second generation save too.
    let bytes2 = Save::capture(&resumed, "TEST.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(bytes, bytes2);
    resumed.step();
    resumed
}

fn until_active(run: &mut Replay, n: usize) {
    for _ in 0..400 {
        if run.logistics().unwrap().expeditions().count() == n {
            return;
        }
        run.step();
    }
    panic!("expected {n} dispatched specialists");
}

#[test]
fn classification_uses_current_amount_and_terrain_not_raw_kind_bits() {
    let mountain = Terrain([Ground::Mountain1; 6]);
    let meadow = Terrain([Ground::Meadow; 6]);
    let desert = Terrain([Ground::Desert; 6]);
    for (res, kind) in [(0x48, 0), (0x50, 1), (0x40, 2), (0x58, 3)] {
        assert_eq!(result(mountain, res), (5, 0));
        for (i, strength) in [0, 0, 1, 1, 2, 2, 2].into_iter().enumerate() {
            assert_eq!(result(mountain, res | ((i as u8) + 1)), (kind, strength));
        }
        assert_eq!(result(meadow, res | 7), (5, 0));
    }
    assert_eq!(result(desert, 0x21), (4, 0));
    assert_eq!(result(meadow, 0x27), (4, 0));
    assert_eq!(result(mountain, 0x21), (5, 0));
    assert_eq!(result(meadow, 0x20), (5, 0));
    assert_eq!(result(meadow, 0x87), (5, 0));
}

#[test]
fn helper_and_tool_leave_once_and_surveys_resume_in_every_phase() {
    let mut world = World::new(32, 32).unwrap();
    world.plane_mut(Layer::Resources).fill(0x24);
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.workers[HELPER] = 2; // One road helper, one potential specialist.
    stock.wares[Material::Hammer as usize] = 1;
    let mut run = setup(&mut world, &r, stock);
    let order = Command::Campaign(Order::Survey(END));
    assert_eq!(send(&mut run, order.clone()), Outcome::Campaign(Ok(())));
    assert_eq!(send(&mut run, order.clone()), Outcome::Campaign(Ok(())));
    assert_eq!(
        run.logistics().unwrap().depot.stock.wares[Material::Hammer as usize],
        1
    );
    until_active(&mut run, 1);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.helpers(), 0);
    assert_eq!(l.depot.stock.wares[Material::Hammer as usize], 0);
    assert_eq!(l.works.production.equipped[Material::Hammer as usize], 1);
    let id = l.expeditions().next().unwrap().id;
    let mut states = [false; 6];
    let (mut attempts, mut occupied) = (0, 0);
    for _ in 0..6000 {
        let l = run.logistics().unwrap();
        let Some(w) = l.workers.get(&id) else { break };
        if let Some(a) = l.field.active.get(&id) {
            if a.surveys > attempts {
                attempts = a.surveys;
                if l.signs_at(w.node).is_none() {
                    // A carrier can settle on a candidate before the worker
                    // arrives. Gold checks IsAlone before the first dig pose.
                    assert!(l
                        .workers()
                        .any(|other| other.id != id && other.node == w.node));
                    occupied += 1;
                }
            }
        }
        let phase = match l.field.active.get(&id).map(|a| &a.phase) {
            Some(Phase::Outbound) => 0,
            Some(Phase::Explore) => 1,
            Some(Phase::Dig(_)) => 2,
            Some(Phase::Find(_)) => 3,
            Some(Phase::Return) => 4,
            None => {
                assert_eq!(w.duty, Duty::Returning);
                5
            }
        };
        if !states[phase] {
            states[phase] = true;
            let restored = resume(&run);
            run.step();
            assert!(run.checkpoint() == restored.checkpoint());
        } else {
            run.step();
        }
    }
    assert_eq!(states, [true; 6]);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    assert_eq!(attempts, 15);
    assert_eq!(l.field.signs.len() + occupied, 15);
    assert!(!l.mailbox().letters.is_empty());
    assert!(l.mailbox().letters.len() < l.field.signs.len());
    assert!(l
        .mailbox()
        .letters
        .iter()
        .all(|m| m.notice == crate::logistics::mail::Notice::Found(4)));
    let (&n, s) = l.field.signs.iter().max_by_key(|(_, s)| s.expires).unwrap();
    let expires = s.expires;
    assert_eq!(l.signs_at(n), Some((4, 0)));
    assert_eq!(run.network().queries().resource(n), 0x24);
    while run.simulation().ticks() < expires - 1 {
        run.step();
    }
    assert_eq!(run.logistics().unwrap().signs_at(n), Some((4, 0)));
    run.step();
    assert!(run.logistics().unwrap().field.signs.is_empty());
    assert_eq!(send(&mut run, order), Outcome::Campaign(Ok(())));
}

#[test]
fn interruption_recovers_position_and_identity_even_during_dig() {
    for (job, cut_road) in [
        (Job::Geologist, false),
        (Job::Scout, false),
        (Job::Scout, true),
    ] {
        let mut world = World::new(32, 32).unwrap();
        let r = WorldRules::uniform_fixture(Ground::Meadow);
        let mut stock = Inventory::default();
        stock.workers[job as usize] = 1;
        let mut run = setup(&mut world, &r, stock);
        let command = Command::Campaign(if job == Job::Scout {
            Order::Scout(END)
        } else {
            Order::Survey(END)
        });
        assert_eq!(send(&mut run, command), Outcome::Campaign(Ok(())));
        until_active(&mut run, 1);
        let id = run.logistics().unwrap().expeditions().next().unwrap().id;
        for _ in 0..600 {
            let l = run.logistics().unwrap();
            let a = &l.field.active[&id];
            if (cut_road && run.network().road_at(l.workers[&id].node).is_some())
                || (!cut_road
                    && ((job == Job::Scout
                        && a.phase == Phase::Explore
                        && !a.route.is_empty()
                        && l.workers[&id].node != END)
                        || a.phase == Phase::Dig(10)))
            {
                break;
            }
            run.step();
        }
        let l = run.logistics().unwrap();
        let at = l.workers[&id].node;
        if job == Job::Geologist {
            assert_eq!(l.field.active[&id].phase, Phase::Dig(10));
        }
        let flag = run.network().flag_at(END).unwrap();
        let edit = if cut_road {
            Edit::RemoveRoad(run.network().road_at(at).unwrap())
        } else {
            Edit::RemoveFlag(flag)
        };
        assert_eq!(
            send(&mut run, Command::Build { player: 0, edit }),
            Outcome::Build(Ok(Change::Removed))
        );
        let l = run.logistics().unwrap();
        assert_eq!(l.workers[&id].node, at);
        assert_eq!(l.workers[&id].job, job);
        assert_eq!(l.depot.stock.workers[job as usize], 0);
        let mut resumed = resume(&run);
        run.step();
        for _ in 0..600 {
            run.step();
            resumed.step();
        }
        assert!(run.checkpoint() == resumed.checkpoint());
        let l = run.logistics().unwrap();
        assert!(l.field.active.is_empty() && l.field.signs.is_empty());
        assert_eq!(l.depot.stock.workers[job as usize], 1);
    }
}

#[test]
fn scouts_share_no_targets_and_never_see_a_goal_before_walking() {
    let mut world = World::new(32, 32).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.workers[Job::Scout as usize] = 1;
    stock.workers[HELPER] = 2; // One road helper, one potential specialist.
    stock.wares[Material::Bow as usize] = 1;
    let mut run = setup(&mut world, &r, stock);
    let scout = Command::Campaign(Order::Scout(END));
    assert_eq!(send(&mut run, scout.clone()), Outcome::Campaign(Ok(())));
    assert_eq!(send(&mut run, scout), Outcome::Campaign(Ok(())));
    until_active(&mut run, 2);
    assert_eq!(run.logistics().unwrap().field.active.len(), 2);
    assert!(run.logistics().unwrap().works.revealed.is_empty());
    let mut resume_run = resume(&run);
    run.step();
    let mut both_out = false;
    for _ in 0..16000 {
        let l = run.logistics().unwrap();
        if l.field.active.len() == 2
            && l.field
                .active
                .values()
                .all(|a| a.phase == Phase::Explore && !a.route.is_empty())
        {
            both_out = true;
            let mut routes = l.field.active.values().map(|a| a.route.back());
            assert_ne!(routes.next(), routes.next());
        }
        if l.depot.stock.workers[Job::Scout as usize] == 2 {
            break;
        }
        run.step();
        resume_run.step();
    }
    assert!(run.checkpoint() == resume_run.checkpoint());
    let l = run.logistics().unwrap();
    assert!(both_out);
    assert!(l.mailbox().letters.is_empty());
    assert!(l
        .works
        .revealed
        .iter()
        .any(|&n| territory::distance(run.network().base.world, HQ, n) > 12));
    assert_eq!(l.depot.stock.workers[Job::Scout as usize], 2);
    assert_eq!(l.works.production.equipped[Material::Bow as usize], 1);
    assert!(l.field.active.is_empty());
}

#[test]
fn legacy_survey_rebind_preserves_worker_and_imports_signs_once() {
    crate::logistics::campaign::tests::synthetic(|n, l, c| {
        let start = n.flag(l.depot.flag).unwrap().position;
        let sign = n.base.world.neighbour(start, Direction::East);
        let base = c.clone();
        c.parties.push(Party {
            trip: Journey::new(start, VecDeque::new()),
            home: l.depot.flag,
            flag: start,
            count: 4,
            back: false,
            surveying: false,
        });
        c.domain.signs.insert(sign, 1);
        let stock = l.depot.stock.clone();
        c.rebind(&base, n, l, 0, false).unwrap();
        assert_eq!(l.depot.stock, stock);
        assert!(c.parties.is_empty() && c.domain.signs.is_empty());
        assert_eq!(l.signs_at(sign), Some((1, 0)));
        assert_eq!(l.expeditions().count(), 1);
        assert_eq!(l.field.active.values().next().unwrap().surveys, 4);
        c.rebind(&base, n, l, 0, false).unwrap();
        assert_eq!(l.expeditions().count(), 1);
        l.validate(n, 0).unwrap();
        l.field.active.values_mut().next().unwrap().phase = Phase::Dig(93);
        assert!(l.validate(n, 0).is_err());
    })
}

#[test]
fn scout_sight_follows_actual_steps_and_exploration_outlasts_the_scout() {
    crate::logistics::campaign::tests::synthetic(|n, l, c| {
        l.depot.stock.workers[Job::Scout as usize] = 1;
        let gate = n.flag(l.depot.flag).unwrap().position;
        assert!(l.can_expedition(n, gate, Job::Scout).is_err());
        assert!(c.visible(gate));
        c.command(Order::Scout(gate), n, l).unwrap();
        let mut rng = GameplayRng::new(0);
        let mut first = None;
        let mut visited = false;
        let mut departed = false;
        for tick in 1..16000 {
            l.advance(n, tick, tick as u16, &mut rng);
            l.advance_field(n, Some(c), &mut rng);
            let Some(actor) = l.expeditions().next() else {
                if !l.field_orders.is_empty() {
                    continue;
                }
                break;
            };
            if let Some(target) = first {
                if territory::distance(n.base.world, actor.at, target) <= 4 {
                    assert!(c.seen(target) && c.visible(target));
                    visited = true;
                } else if visited {
                    departed = true;
                    break;
                }
            } else if let Some(&target) = l.field.active[&actor.id].route.back() {
                assert!(!c.seen(target) && !c.visible(target));
                first = Some(target);
            }
        }
        let target = first.unwrap();
        assert!(visited && departed && c.seen(target) && c.visible(target));
    });
}

#[test]
fn inaccessible_survey_and_missing_tool_do_not_create_workers_or_signs() {
    let mut world = World::new(32, 32).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.workers[HELPER] = 2; // One road helper, one potential specialist.
    let mut run = setup(&mut world, &r, stock);
    for order in [Order::Survey(END), Order::Scout(END)] {
        assert_eq!(
            send(&mut run, Command::Campaign(order)),
            Outcome::Campaign(Ok(()))
        );
    }
    while run.simulation().ticks() < 16 {
        run.step();
    }
    assert!(run.logistics().unwrap().field_orders.is_empty());
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.helpers(), 1);
    assert!(l.field.active.is_empty());

    crate::logistics::campaign::tests::synthetic(|n, l, c| {
        let gate = n.flag(l.depot.flag).unwrap().position;
        l.depot.stock.workers[Job::Geologist as usize] = 1;
        for d in Direction::ALL {
            if d != Direction::NorthWest {
                n.set_object(n.base.world.neighbour(gate, d), 0xcc01);
            }
        }
        let mut rng = GameplayRng::new(0);
        c.command(Order::Survey(gate), n, l).unwrap();
        for tick in 1..150 {
            l.advance(n, tick, tick as u16, &mut rng);
            l.advance_field(n, Some(c), &mut rng);
        }
        assert!(l.field.active.is_empty() && l.field.signs.is_empty());
        assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    })
}

#[test]
fn simultaneous_geologists_do_not_replace_existing_signs_or_duplicate_workers() {
    let mut world = World::new(32, 32).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.workers[Job::Geologist as usize] = 2;
    let mut run = setup(&mut world, &r, stock);
    let command = Command::Campaign(Order::Survey(END));
    assert_eq!(send(&mut run, command.clone()), Outcome::Campaign(Ok(())));
    for _ in 0..24 {
        run.step();
    }
    assert_eq!(send(&mut run, command), Outcome::Campaign(Ok(())));
    let mut assigned = false;
    let mut first = BTreeMap::new();
    for _ in 0..5000 {
        let l = run.logistics().unwrap();
        {
            let mut diggers = l.expeditions().filter(|e| e.work.is_some());
            if let (Some(a), Some(b)) = (diggers.next(), diggers.next()) {
                assert_ne!(a.at, b.at);
                assigned = true;
            }
        }
        for (&n, &s) in &l.field.signs {
            assert_eq!(s.kind, 5);
            assert_eq!(*first.entry(n).or_insert(s), s);
        }
        if l.depot.stock.workers[Job::Geologist as usize] == 2 {
            break;
        }
        run.step();
    }
    assert!(assigned);
    let l = run.logistics().unwrap();
    assert!(l.field.active.is_empty());
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 2);
    assert!((16..=30).contains(&first.len()));
}

#[test]
#[ignore = "requires German Gold game files"]
fn german_scout_reaches_ordered_flag_then_explores_and_persists_sight() {
    use crate::assets::Map;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mission = Mission::load(&root, 1).unwrap();
    let mut map = Map::load(&root.join(mission.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run = Replay::mission(&mut map.world, &rules, mission, stock, 1234).unwrap();
    let before = run.campaign().unwrap().explored_count();
    let depot = run.logistics().unwrap().depot();
    let home = depot.flag;
    assert_eq!(depot.stock.workers[Job::Scout as usize], 8);
    let mut destination = run.network().flag(home).unwrap().position;
    for edit in [
        Edit::Begin(home, Kind::Land),
        Edit::Step(Direction::SouthEast),
        Edit::Step(Direction::SouthEast),
        Edit::Finish,
    ] {
        assert!(matches!(
            send(&mut run, Command::Build { player: 0, edit }),
            Outcome::Build(Ok(_))
        ));
        if let Edit::Step(d) = edit {
            destination = run.world().neighbour(destination, d);
        }
    }
    run.logistics()
        .unwrap()
        .can_expedition(run.network(), destination, Job::Scout)
        .unwrap();
    assert_eq!(
        send(&mut run, Command::Campaign(Order::Scout(destination))),
        Outcome::Campaign(Ok(()))
    );
    until_active(&mut run, 1);
    let mut reached = false;
    for _ in 0..850 {
        let at = run.logistics().unwrap().expeditions().next().unwrap().at;
        reached |= at == destination;
        if run.campaign().unwrap().explored_count() > before {
            break;
        }
        run.step();
    }
    assert!(reached);
    assert!(run.campaign().unwrap().explored_count() > before);
    let mut twin = resume(&run);
    run.step();
    for _ in 0..300 {
        twin.step();
        run.step();
    }
    assert!(run.checkpoint() == twin.checkpoint());
}

#[test]
#[ignore = "requires German Gold game files"]
fn german_survey_on_akarte07_reports_actual_ore_and_water_without_extraction() {
    use crate::assets::Map;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap();
    let initial = run.logistics().unwrap().depot().stock.workers[Job::Geologist as usize];
    let hq = run.logistics().unwrap().depot().flag;
    let mut previous = hq;
    for (d, count) in [
        (Direction::West, 3),
        (Direction::SouthWest, 3),
        (Direction::West, 2),
        (Direction::East, 3),
    ] {
        let start = if d == Direction::East { hq } else { previous };
        for edit in std::iter::once(Edit::Begin(start, Kind::Land))
            .chain(std::iter::repeat_n(Edit::Step(d), count))
            .chain([Edit::Finish])
        {
            match send(&mut run, Command::Build { player: 0, edit }) {
                Outcome::Build(Ok(Change::Built { to, .. })) => previous = to,
                Outcome::Build(Ok(_)) => {}
                other => panic!("unexpected road edit {other:?}"),
            }
        }
    }
    for at in [Node { x: 6, y: 55 }, Node { x: 16, y: 52 }] {
        for _ in 0..400 {
            if run
                .logistics()
                .unwrap()
                .can_expedition(run.network(), at, Job::Geologist)
                .is_ok()
            {
                break;
            }
            run.step();
        }
        assert_eq!(
            send(&mut run, Command::Campaign(Order::Survey(at))),
            Outcome::Campaign(Ok(()))
        );
    }
    let mut cues = BTreeSet::new();
    for _ in 0..6000 {
        let l = run.logistics().unwrap();
        for e in l.expeditions() {
            if let Some(frame) = l.field_pose(e.id) {
                cues.insert(frame.sound);
            }
        }
        if l.field_orders.is_empty() && l.depot.stock.workers[Job::Geologist as usize] == initial {
            break;
        }
        run.step();
    }
    assert!(cues.is_superset(&BTreeSet::from([6, 31, 57])));
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], initial);
    let mut kinds = BTreeSet::new();
    let q = run.network().queries();
    for (&at, s) in &l.field.signs {
        let original = run.world().get(Layer::Resources, at);
        assert_eq!(q.resource(at), original);
        assert_eq!((s.kind, s.size), result(q.terrain(at), original));
        kinds.insert(s.kind);
    }
    assert!(kinds.contains(&4) && kinds.contains(&2), "{kinds:?}");

    // A shadow alone can look like an empty site. Check the actual indexed
    // foreground against the installed sprite at a surveyed node of each kind.
    use crate::assets::{FlagSprites, Graphics, Workers};
    use crate::render::{Camera, Renderer, WIDTH};
    let graphics = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &graphics, &flags).unwrap();
    let mut renderer = Renderer::new(run.world(), &graphics);
    for kind in [2, 4] {
        assert!(
            l.field
                .signs
                .iter()
                .filter(|(_, s)| s.kind == kind)
                .any(|(&n, s)| {
                    let sprite = graphics
                        .shape(680 + 3 * usize::from(kind) + usize::from(s.size))
                        .unwrap();
                    let cam = Camera::at_site(run.world(), run.network(), n);
                    let (x, y) = cam.screen(run.world(), run.network(), n);
                    let pixels = renderer.draw_settlement(cam, 0, &run, &flags, &workers);
                    sprite.spans.iter().all(|span| {
                        let left = (y + span.y) as usize * WIDTH + (x + span.x) as usize;
                        span.pixels
                            .iter()
                            .enumerate()
                            .all(|(i, &id)| pixels[left + i] == graphics.palette[usize::from(id)])
                    })
                }),
            "no unobscured marker for kind {kind}"
        );
    }
}

#[test]
fn geologist_replaces_small_stones_and_sign_expiry_leaves_bare_ground() {
    super::super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        net.set_object(at, crate::world::SMALL_STONES);
        l.survey_result(net, at, Some(c));
        assert!(l.signs_at(at).is_some());
        assert_eq!(net.queries().object(at), 0);
        l.tick = l.field.signs[&at].expires;
        l.advance_field(net, Some(c), &mut GameplayRng::new(0));
        assert!(l.signs_at(at).is_none());
        assert_eq!(net.queries().object(at), 0);
    })
}

#[test]
fn survey_on_opposite_shores_preserves_the_near_path_and_start() {
    let mut w = World::new(64, 64).unwrap();
    let mut r = WorldRules::uniform_fixture(Ground::Meadow);
    r.grounds[1] = Ground::Water;
    for side in [Layer::Lower, Layer::Right] {
        for (i, t) in w.plane_mut(side).iter_mut().enumerate() {
            *t = u8::from(matches!(i%64, 10..=15|40..=45));
        }
    }
    let start = Node { x: 7, y: 0 };
    let close = Node { x: 5, y: 62 };
    let distant = Node { x: 18, y: 0 };
    let candidates = [start, close, distant];
    let full = reachable(&Network::new(&w, &r), start, &candidates);
    assert!(!full.contains_key(&distant));
    w.prepare_walk_regions(&r);
    let net = Network::new(&w, &r);
    let nearby = reachable(&net, start, &candidates);
    assert_eq!(trace(&full, close), trace(&nearby, close));
    assert!(trace(&nearby, start).is_empty());
    assert!(!nearby.contains_key(&distant));
    assert!(nearby.len() < full.len());
    assert_eq!(reachable(&net, start, &[distant]).len(), 1);
}

#[test]
fn active_expeditions_reject_never_allocated_flags() {
    let mut w = World::new(32, 32).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.workers[Job::Geologist as usize] = 1;
    let mut run = setup(&mut w, &rules, stock);
    assert_eq!(
        send(&mut run, Command::Campaign(Order::Survey(END))),
        Outcome::Campaign(Ok(()))
    );
    until_active(&mut run, 1);
    run.settlement_turn(|net, l| {
        assert!(l.validate_expeditions(net).is_ok());
        l.field.active.values_mut().next().unwrap().flag = FlagId::UNASSIGNED;
        assert!(l.validate_expeditions(net).is_err());
    });
}
