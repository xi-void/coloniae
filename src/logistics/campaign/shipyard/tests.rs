use super::*;
use crate::logistics::campaign::tests::{roman_coast, synthetic};
use crate::sim::replay::{
    save::{Save, Scenario},
    Command, Outcome, Replay, Stamp,
};

const WEST: Node = Node { x: 8, y: 11 };
const EAST: Node = Node { x: 17, y: 11 };

fn send(run: &mut Replay, cmd: Command) -> Outcome {
    run.schedule(
        Stamp {
            tick: run.simulation().ticks() + 1,
            sequence: 0,
        },
        cmd,
    )
    .unwrap();
    run.step()[0].outcome
}

fn resume<'a>(run: &Replay<'a>) -> Replay<'a> {
    let save = Save::capture(run, "synthetic.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    Save::decode(&save).unwrap().resume(run).unwrap()
}

fn step(net: &mut Network, l: &mut Logistics, c: &mut Campaign, rng: &mut GameplayRng) {
    let t = l.tick + 1;
    l.advance(net, t, (t + 1) as u16, rng);
    c.advance_yards(net, l, rng);
}

fn staff(net: &mut Network, l: &mut Logistics, n: Node) -> FlagId {
    let f = l.found_site(net, 0, n, BuildingKind::Shipyard).unwrap();
    let worker = l
        .new_worker(
            l.depot.flag,
            n,
            Job::Shipwright,
            Direction::SouthEast,
            Duty::Workplace(f, Task::Inside),
        )
        .id;
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.assigned = Some(worker);
    b.completed = Some(l.tick);
    b.stage = Stage::Ready;
    b.home = true;
    b.manned = true;
    b.stock[BOARD] = 2;
    l.works.vacant.remove(&f);
    l.works.index(f);
    f
}

#[test]
fn two_yards_build_with_road_deliveries_real_hammers_and_independent_workers() {
    roman_coast(|net, l, c| {
        let start = &mut l.depot.stock;
        start.workers[HELPER] = 14;
        start.workers[Job::Builder as usize] = 2;
        start.wares[Material::Hammer as usize] = 2;
        start.wares[BOARD] = 30;
        start.wares[Material::Stone as usize] = 6;
        let mut run = Replay::prepared(
            Network {
                base: net.base,
                state: net.state.clone(),
            },
            l.clone(),
            42,
        )
        .with_test_campaign(c.clone());
        let hq = net.flag(l.depot.flag).unwrap().position;
        for at in [WEST, EAST] {
            let outcome = send(
                &mut run,
                Command::Found {
                    player: 0,
                    at,
                    kind: BuildingKind::Shipyard,
                },
            );
            let Outcome::Found(Ok(flag)) = outcome else {
                panic!("{at:?}: {outcome:?}")
            };
            let gate = run.network().flag(flag).unwrap().position;
            for cmd in [
                Command::BeginLand {
                    player: 0,
                    at: gate,
                },
                Command::RoadTo { player: 0, at: hq },
            ] {
                let o = send(&mut run, cmd);
                assert!(matches!(o, Outcome::Build(Ok(_))), "{o:?}");
            }
        }
        let mut stages = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut simultaneous = false;
        let mut resumed = None;
        for _ in 0..22000 {
            for at in [WEST, EAST] {
                if run.logistics().unwrap().building_at(at).unwrap().stage == Stage::Ready
                    && !run.campaign().unwrap().building_ships(at)
                {
                    assert_eq!(
                        send(&mut run, Command::Campaign(Order::Ships(at))),
                        Outcome::Campaign(Ok(()))
                    );
                }
            }
            run.step();
            if let Some(copy) = &mut resumed {
                let copy: &mut Replay = copy;
                copy.step();
            }
            let l = run.logistics().unwrap();
            let c = run.campaign().unwrap();
            let hulls: Vec<_> = c
                .maritime
                .yards
                .values()
                .filter_map(|y| {
                    hull_boards(run.network().queries().object(y.shore)).map(|k| (y.shore, k))
                })
                .collect();
            if hulls.len() == 2 {
                assert_ne!(hulls[0].0, hulls[1].0);
                simultaneous = true;
            }
            for &(shore, count) in &hulls {
                assert!(!run.network().queries().site(shore).can_pass);
                stages.insert(count);
            }
            let mut save_now = false;
            for w in l.workers().filter(|w| w.job == Job::Shipwright) {
                let state = match w.duty {
                    Duty::Workplace(_, Task::Shipwright { pose: None, .. }) => {
                        assert_eq!(l.ware(w.cargo.unwrap()).unwrap().material, Material::Board);
                        "carrying"
                    }
                    Duty::Workplace(_, Task::Shipwright { pose: Some(21), .. }) => {
                        assert!(w.cargo.is_none() && l.work_pose(w).is_some());
                        "working"
                    }
                    Duty::Workplace(_, Task::Haul) => "returning",
                    Duty::Workplace(_, Task::Inside) if !hulls.is_empty() => "waiting",
                    _ => continue,
                };
                save_now |= seen.insert(state);
            }
            if save_now
                || (simultaneous && seen.insert("two hulls"))
                || (!c.ships().is_empty() && seen.insert("launched"))
            {
                let copy = resume(&run);
                assert!(copy.checkpoint() == run.checkpoint());
                if simultaneous && resumed.is_none() {
                    resumed = Some(copy);
                }
            }
            if c.ships().len() == 2 {
                assert!(c.ships().iter().all(|v| water(run.network(), v.position())));
                assert_eq!(l.works.production.equipped[Material::Hammer as usize], 2);
                assert_eq!(l.works.production.used[BOARD], 26);
                assert_eq!(l.works.stats.boards_used, 4);
                assert_eq!(l.works.stats.stones_used, 6);
                assert_eq!(l.works.production.produced[Material::Boat as usize], 0);
                assert_eq!(l.workers().filter(|w| w.job == Job::Shipwright).count(), 2);
                assert_eq!(stages, (1..=12).collect());
                assert_eq!(seen.len(), 6);
                assert!(resumed.unwrap().checkpoint() == run.checkpoint());
                eprintln!(
                    "two ship launches by tick {} with 26 boards, two hammers, six restore states",
                    l.tick
                );
                return;
            }
        }
        panic!(
            "no launch: {:?}, {:?}, {:?}",
            seen,
            run.logistics().unwrap().buildings().collect::<Vec<_>>(),
            run.logistics().unwrap().depot().stock
        );
    })
}

#[test]
fn saved_work_requires_one_board_then_a_valid_pose_at_the_assigned_shore() {
    roman_coast(|net, l, c| {
        let f = staff(net, l, WEST);
        c.command(Order::Ships(WEST), net, l).unwrap();
        let mut rng = GameplayRng::new(0);
        for _ in 0..94 {
            step(net, l, c, &mut rng)
        }
        let id = l.building(f).unwrap().assigned.unwrap();
        let target = c.maritime.yards[&WEST].shore;
        let cargo = l.workers[&id].cargo.unwrap();
        assert_eq!(l.production_stats().used[BOARD], 0);
        assert_eq!(l.building(f).unwrap().stock[BOARD], 1);
        l.validate(net, l.tick).unwrap();
        assert!(c.maritime.valid_yards(net.base.world, l));
        let mut wrong_load = l.clone();
        wrong_load.wares.get_mut(&cargo).unwrap().material = Material::Boat;
        assert!(wrong_load.validate(net, l.tick).is_err());
        let mut unclaimed = l.clone();
        unclaimed.works.claims.remove(&target);
        assert!(unclaimed.validate(net, l.tick).is_err());
        let mut wrong_yard = c.maritime.clone();
        wrong_yard.yards.get_mut(&WEST).unwrap().shore = WEST;
        assert!(!wrong_yard.valid_yards(net.base.world, l));

        for _ in 0..500 {
            step(net, l, c, &mut rng);
            if l.workers[&id].cargo.is_none() {
                break;
            }
        }
        let work = |i| {
            Duty::Workplace(
                f,
                Task::Shipwright {
                    target,
                    pose: Some(i),
                },
            )
        };
        assert_eq!(l.workers[&id].duty, work(0));
        assert!(l.ware(cargo).is_none());
        assert_eq!(l.production_stats().used[BOARD], 1);
        let mut invalid_step = l.clone();
        invalid_step.workers.get_mut(&id).unwrap().duty = work(l.works.scripts.shipwright.len());
        assert!(invalid_step.validate(net, l.tick).is_err());
        for i in 0..l.works.scripts.shipwright.len() {
            assert_eq!(l.workers[&id].duty, work(i));
            l.validate(net, l.tick).unwrap();
            assert_eq!(hull_boards(net.queries().object(target)), None);
            step(net, l, c, &mut rng);
        }
        assert_eq!(hull_boards(net.queries().object(target)), Some(1));
        assert_eq!(l.production_stats().used[BOARD], 1);
        assert_eq!(l.workers[&id].duty, Duty::Workplace(f, Task::Haul));
        l.validate(net, l.tick).unwrap();
        net.set_object(target, HULL | 3);
        assert!(l.validate(net, l.tick).is_err());
    })
}

#[test]
fn delayed_shore_failure_does_not_spend_a_board() {
    roman_coast(|net, l, c| {
        let yard = Node { x: 12, y: 18 };
        let f = staff(net, l, yard);
        c.command(Order::Ships(yard), net, l).unwrap();
        assert!(c.building_ships(yard));
        let mut rng = GameplayRng::new(0);
        for _ in 0..45 {
            step(net, l, c, &mut rng)
        }
        assert!(!c.building_ships(yard));
        assert_eq!(l.mailbox.letters.back().unwrap().notice, Notice::NoShore);
        assert_eq!(l.works.production.used[BOARD], 0);
        assert_eq!(l.building(f).unwrap().stock[BOARD], 2);
        for _ in 0..48 {
            step(net, l, c, &mut rng)
        }
        assert_eq!(l.works.production.used[BOARD], 1);
        assert!(l.building(f).unwrap().work_since.is_some());
        // Changing the next recipe cannot eat the boat that's already under way.
        c.command(Order::Ships(yard), net, l).unwrap();
        for _ in 0..672 {
            step(net, l, c, &mut rng)
        }
        assert_eq!(
            l.building(f).unwrap().pending_output(),
            Some(Material::Boat)
        );
        assert_eq!(l.works.production.used[BOARD], 1);
    })
}

#[test]
fn stopped_or_switched_away_from_ships_finishes_this_board_only() {
    roman_coast(|net, l, c| {
        let f = staff(net, l, WEST);
        c.command(Order::Ships(WEST), net, l).unwrap();
        let mut rng = GameplayRng::new(0);
        for _ in 0..94 {
            step(net, l, c, &mut rng)
        }
        let shore = c.maritime.yards[&WEST].shore;
        let id = l.building(f).unwrap().assigned.unwrap();
        assert!(l.workers[&id].cargo.is_some());
        c.command(Order::Ships(WEST), net, l).unwrap();
        assert!(l.manage(0, Manage::Production(f, false)));
        for _ in 0..1200 {
            step(net, l, c, &mut rng)
        }
        assert_eq!(l.works.production.used[BOARD], 1);
        assert_eq!(hull_boards(net.queries().object(shore)), Some(1));
        assert!(l.building(f).unwrap().home);
        assert!(l.building(f).unwrap().pending_output().is_none());
        c.command(Order::Ships(WEST), net, l).unwrap();
        assert!(l.manage(0, Manage::Production(f, true)));
        for _ in 0..48 {
            step(net, l, c, &mut rng)
        }
        let pos = l.workers[&id].node;
        let cargo = l.workers[&id].cargo.unwrap();
        assert!(c.can_demolish(WEST));
        assert!(l.demolish(net, 0, WEST));
        c.removed(net, l, WEST, f);
        let w = &l.workers[&id];
        assert_eq!(
            (w.duty, w.node, w.cargo),
            (Duty::Returning, pos, Some(cargo))
        );
        assert_eq!(l.wares[&cargo].location, Location::Carried(id));
        assert_eq!(hull_boards(net.queries().object(shore)), Some(1));
        assert_eq!(l.production_stats().used[BOARD], 1);
        l.validate(net, l.tick).unwrap();
    })
}

#[test]
fn legacy_outbound_and_partial_hull_rebind_to_one_employee() {
    roman_coast(|net, l, c| {
        let f = staff(net, l, EAST);
        let id = l.building(f).unwrap().assigned.unwrap();
        let shore = Node { x: 17, y: 8 };
        let start = net.flag(f).unwrap().position;
        l.works.production.used[BOARD] = 6;
        c.maritime.yards.insert(
            EAST,
            Yard {
                shore,
                legacy_boards: 5,
                legacy_trip: Some(Journey::new(start, VecDeque::new())),
                boats: false,
            },
        );
        c.maritime.bind_yards(net, l).unwrap();
        assert_eq!(l.workers[&id].node, start);
        assert!(l.workers[&id].cargo.is_some());
        assert_eq!(l.production_stats().used[BOARD], 5);
        assert_eq!(hull_boards(net.queries().object(shore)), Some(5));
        let mut rng = GameplayRng::new(0);
        for _ in 0..500 {
            step(net, l, c, &mut rng)
        }
        assert_eq!(hull_boards(net.queries().object(shore)), Some(6));
        assert_eq!(l.production_stats().used[BOARD], 6);
        assert_eq!(l.building(f).unwrap().stock[BOARD], 2);
        assert_eq!(l.workers[&id].duty, Duty::Workplace(f, Task::Inside));
    })
}

#[test]
fn obstruction_before_delivery_returns_the_same_board_through_the_gate() {
    roman_coast(|net, l, c| {
        let f = staff(net, l, WEST);
        c.command(Order::Ships(WEST), net, l).unwrap();
        let mut rng = GameplayRng::new(0);
        for _ in 0..94 {
            step(net, l, c, &mut rng)
        }
        let target = c.maritime.yards[&WEST].shore;
        let worker = l.building(f).unwrap().assigned.unwrap();
        let id = l.workers[&worker].cargo.unwrap();
        net.set_object(target, 0xcc01);
        let mut saw_entry = false;
        for _ in 0..500 {
            step(net, l, c, &mut rng);
            let w = &l.workers[&worker];
            if w.duty == Duty::Workplace(f, Task::Enter) {
                saw_entry = true;
                assert_eq!(w.cargo, Some(id));
                assert_eq!(l.building(f).unwrap().inbound[BOARD], 1);
                l.validate(net, l.tick).unwrap();
            }
            if l.building(f).unwrap().home {
                break;
            }
        }
        assert!(saw_entry);
        assert!(l.ware(id).is_none());
        assert_eq!(l.building(f).unwrap().stock[BOARD], 2);
        assert_eq!(l.building(f).unwrap().inbound[BOARD], 0);
        assert_eq!(l.production_stats().used[BOARD], 0);
        assert_eq!(net.queries().object(target), 0xcc01);
    })
}

#[test]
#[ignore = "requires German Gold"]
fn installed_hull_script_has_walking_cargo_work_shadows_and_cues() {
    use crate::assets::{FlagSprites, Graphics, Workers};
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    let script = &start.scripts.shipwright;
    assert_eq!(script.len(), 56);
    let cues: Vec<_> = script
        .iter()
        .enumerate()
        .filter(|(_, pose)| pose.sound != 0)
        .map(|(i, pose)| (i, pose.sound))
        .collect();
    assert_eq!(
        cues,
        [(15, 28), (20, 22), (22, 28), (27, 22), (43, 28), (48, 22)]
    );
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    for pose in script {
        assert!(!pose.figure);
        assert!(art.work[usize::from(pose.picture)].is_some());
    }
    for i in 0..3 {
        let ship = gfx.boats[24 + 2 * i].as_ref().unwrap();
        let shade = gfx.boats[25 + 2 * i].as_ref().unwrap();
        assert!(!ship.spans.is_empty());
        assert!(!shade.spans.is_empty());
        assert!(shade.spans.iter().all(|s| s.pixels.is_empty()));
    }
    for dir in 0..6 {
        for phase in 0..8 {
            let at = |load| art.pose(0, Job::Shipwright, load, false, dir, phase);
            assert!(!std::ptr::eq(at(None), at(Some(Material::Board))));
            assert!(!std::ptr::eq(
                at(Some(Material::Boat)),
                at(Some(Material::Board))
            ));
        }
    }
}

#[test]
fn world_campaign_keeps_the_boat_recipe() {
    synthetic(|net, l, c| {
        let f = staff(net, l, WEST);
        assert!(c.world_mode());
        assert!(!c.ship_selection());
        assert!(c.command(Order::Ships(WEST), net, l).is_err());
        assert!(!c.building_ships(WEST));
        let mut rng = GameplayRng::new(0);
        for _ in 0..45 {
            step(net, l, c, &mut rng)
        }
        assert!(l.building(f).unwrap().work_since.is_some());
        assert_eq!(l.works.production.used[BOARD], 1);
    })
}
