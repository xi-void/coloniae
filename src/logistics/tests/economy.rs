use super::*;

// Reserved requests still belong to HQ. An output waiting inside has no
// WareId yet. Count carried cargo via the global register exactly once.
pub(super) fn conserved(l: &Logistics, initial: &[(Material, u64)]) {
    let stats = l.production_stats();
    for &(m, count) in initial {
        let i = m as usize;
        let stock = l
            .depots()
            .map(|d| u64::from(d.stock.wares()[i]))
            .sum::<u64>();
        let cargo = l
            .wares()
            .filter(|(_, w)| w.material == m && w.location != Location::Reserved)
            .count() as u64;
        let local = l
            .buildings()
            .map(|b| u64::from(b.stock[i]) + u64::from(b.pending_output() == Some(m)))
            .sum::<u64>();
        let used = stats.used[i]
            + stats.equipped[i]
            + match m {
                Material::Board => l.economy().boards_used,
                Material::Stone => l.economy().stones_used,
                _ => 0,
            };
        assert_eq!(
            count + stats.produced[i],
            stock + cargo + local + used,
            "{m:?} at {}",
            l.tick
        );
    }
}

fn one_site<'a>(
    w: &'a mut World,
    r: &'a WorldRules,
    mut s: GoldStart,
    kind: BuildingKind,
) -> Replay<'a> {
    s.inventory.workers[Job::Builder as usize] = 1;
    s.inventory.wares[Material::Stone as usize] = 2;
    let mut run = Replay::with_hq(w, r, START, s, 1234).unwrap();
    east(&mut run);
    let at = DEST.adjacent(NorthWest);
    assert!(matches!(
        send(
            &mut run,
            Command::Found {
                player: 0,
                at,
                kind
            }
        ),
        Outcome::Found(Ok(_))
    ));
    run
}

fn terrain(w: &mut World, p: Node) {
    for (layer, n) in [
        (Layer::Lower, p.adjacent(NorthEast)),
        (Layer::Right, p),
        (Layer::Lower, p),
        (Layer::Right, p.adjacent(West)),
        (Layer::Lower, p.adjacent(NorthWest)),
        (Layer::Right, p.adjacent(NorthWest)),
    ] {
        let i = (n.x + n.y * w.width()) as usize;
        w.plane_mut(layer)[i] = 1;
    }
}

fn run_for(run: &mut Replay, n: usize) {
    for _ in 0..n {
        assert!(run.step().is_empty());
    }
    run.logistics().unwrap().works.check_demand();
}

#[test]
fn single_deposit_meals_tools_and_exhaustion() {
    use BuildingKind::*;
    use Material::*;
    let site = DEST.adjacent(NorthWest);
    let i = (site.x + site.y * 32) as usize;
    for (k, ore, m) in [
        (CoalMine, 0x40, Coal),
        (IronMine, 0x48, Ore),
        (GoldMine, 0x50, Gold),
        (GraniteMine, 0x58, Stone),
    ] {
        let (mut w, mut rules) = flat();
        rules.grounds[1] = Ground::Mountain1;
        terrain(&mut w, site);
        w.plane_mut(Layer::Resources)[i] = ore | 1;
        let mut s = fixture(8, 4);
        s.inventory.wares[Pickaxe as usize] = 1;
        s.inventory.wares[Bread as usize] = 2;
        let mut run = one_site(&mut w, &rules, s, k);
        run_for(&mut run, 7500);
        let l = run.logistics().unwrap();
        let stats = l.production_stats();
        assert_eq!(
            l.buildings().next().unwrap().blocked,
            Some(Blocker::Exhausted)
        );
        assert_eq!(
            (
                stats.used[Bread as usize],
                stats.stored[m as usize],
                stats.equipped[Pickaxe as usize]
            ),
            (1, 1, 1)
        );
        assert_eq!(l.mailbox().serial(), 1);
        assert_eq!(l.mailbox().letters[0].notice, mail::Notice::NoOre);
        assert_eq!(l.mailbox().letters[0].building, Some(k as u8));
        assert_eq!(l.mailbox().letters[0].at, Some(site));
        assert_eq!(run.network().queries().resource(site), ore);
        assert_eq!(run.world().get(Layer::Resources, site), ore | 1);
        conserved(
            l,
            &[
                (Bread, 2),
                (Pickaxe, 1),
                (m, if m == Stone { 2 } else { 0 }),
            ],
        );
    }
}

#[test]
fn missing_food_or_miner_preserves_ore() {
    use Material::*;
    let site = DEST.adjacent(NorthWest);
    for equipped in [false, true] {
        let (mut w, mut r) = flat();
        r.grounds[1] = Ground::Mountain1;
        terrain(&mut w, site);
        w.plane_mut(Layer::Resources)[(site.x + 32 * site.y) as usize] = 0x4b;
        let mut s = fixture(8, 4);
        s.inventory.wares[Pickaxe as usize] = u16::from(equipped);
        s.inventory.wares[Ham as usize] = u16::from(!equipped);
        let mut run = one_site(&mut w, &r, s, BuildingKind::IronMine);
        run_for(&mut run, 6000);
        let l = run.logistics().unwrap();
        assert_eq!(
            l.buildings().next().unwrap().blocked,
            Some(if equipped {
                Blocker::NoFood
            } else {
                Blocker::NoWorker(Job::Miner)
            })
        );
        assert_eq!(run.network().queries().resource(site), 0x4b);
        assert_eq!(l.production_stats().extracted, 0);
        assert_eq!(l.mailbox().serial(), 0);
    }
}

#[test]
fn fishing_uses_the_shore_and_cannot_borrow_from_the_resource_tag() {
    use Material::*;
    let (mut w, mut r) = flat();
    let spot = Node { x: 23, y: 16 };
    terrain(&mut w, spot);
    r.grounds[1] = Ground::Water;
    w.plane_mut(Layer::Resources)[16 * 32 + 23] = 0x81;
    let mut s = fixture(8, 2);
    s.inventory.wares[Rod as usize] = 1;
    let mut run = one_site(&mut w, &r, s, BuildingKind::Fishery);
    let mut at_shore = false;
    for _ in 0..5000 {
        run.step();
        for worker in run.logistics().unwrap().workers() {
            assert_ne!(worker.node, spot);
            if let Duty::Workplace(
                _,
                Task::Outside {
                    work: Outdoor::Fish(dir),
                    pose: Some(_),
                    ..
                },
            ) = worker.duty
            {
                assert_eq!(worker.node.adjacent(dir), spot);
                at_shore = true;
            }
        }
    }
    assert!(at_shore);
    let l = run.logistics().unwrap();
    assert_eq!(run.network().queries().resource(spot), 0x80);
    assert_eq!(l.production_stats().stored[Fish as usize], 1);
    assert!(l.buildings().next().unwrap().exhausted);
    assert_eq!(l.mailbox().serial(), 1);
    assert_eq!(l.mailbox().letters[0].notice, mail::Notice::NoFish);
    conserved(l, &[(Fish, 0), (Rod, 1)]);
}

#[test]
fn ordered_priorities_are_bounded_and_food_is_shared() {
    use Material::*;
    use Priority::*;
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 5, 0);
    let adjust = |player, which| Command::Adjust {
        player,
        which,
        up: true,
    };
    let mine = BuildingKind::CoalMine;
    let p = Input(mine, Fish);
    assert_eq!(send(&mut run, adjust(1, p)), Outcome::Adjusted(None));
    assert_eq!(
        send(&mut run, adjust(0, Tool(Bread))),
        Outcome::Adjusted(None)
    );
    assert_eq!(send(&mut run, adjust(0, p)), Outcome::Adjusted(Some(80)));
    for m in [Fish, Bread, Ham] {
        assert_eq!(run.logistics().unwrap().priorities().weight(mine, m), 80);
    }
    for _ in 0..6 {
        send(&mut run, adjust(0, p));
    }
    assert_eq!(run.logistics().unwrap().priorities().get(p), Some(100));
}

#[test]
fn metalworker_respects_zero_weights_and_supplies_a_real_tool() {
    use Material::*;
    let (mut w, r) = flat();
    let mut s = fixture(8, 3);
    s.priorities.tools.fill(0);
    s.inventory.wares[Iron as usize] = 1;
    s.inventory.wares[Tongs as usize] = 1;
    let mut run = one_site(&mut w, &r, s, BuildingKind::Metalworks);
    run_for(&mut run, 5000);
    let l = run.logistics().unwrap();
    assert_eq!(
        l.buildings().next().unwrap().blocked,
        Some(Blocker::NoToolSelected)
    );
    assert_eq!(l.production_stats().used[Iron as usize], 0);
    assert_eq!(
        send(
            &mut run,
            Command::Adjust {
                player: 0,
                which: Priority::Tool(Pickaxe),
                up: true
            }
        ),
        Outcome::Adjusted(Some(10))
    );
    run_for(&mut run, 2000);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot().stock.wares()[Pickaxe as usize], 1);
    assert_eq!(l.production_stats().used[Board as usize], 1);
    conserved(
        l,
        &[(Board, 3), (Stone, 2), (Iron, 1), (Pickaxe, 0), (Tongs, 1)],
    );
}

#[test]
fn smelter_requires_both_inputs_and_well_does_not_drain() {
    use Material::*;
    let (mut w, r) = flat();
    let mut s = fixture(10, 2);
    s.inventory.wares[Ore as usize] = 1;
    s.inventory.workers[Job::Founder as usize] = 1;
    let mut run = one_site(&mut w, &r, s, BuildingKind::Smelter);
    run_for(&mut run, 5500);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().used[Ore as usize], 0);
    assert_eq!(
        l.buildings().next().unwrap().blocked,
        Some(Blocker::Missing(Coal))
    );
    conserved(l, &[(Ore, 1), (Iron, 0)]);
    let (mut w, r) = flat();
    let site = DEST.adjacent(NorthWest);
    w.plane_mut(Layer::Resources)[(site.y * 32 + site.x) as usize] = 0x21;
    let mut run = one_site(&mut w, &r, fixture(8, 2), BuildingKind::Well);
    run_for(&mut run, 6000);
    let l = run.logistics().unwrap();
    assert!(l.production_stats().stored[Water as usize] > 3);
    assert_eq!(l.mailbox().serial(), 0);
    assert_eq!(run.network().queries().resource(site), 0x21);
    conserved(l, &[(Water, 0)]);
}

#[test]
fn existing_fields_use_the_tree_gate_and_all_256_rows() {
    let (mut w, r) = flat();
    for y in 0..=2 {
        w.plane_mut(Layer::ObjectHigh)[y * 32] = 0xd1;
    }
    let mut run = start(&mut w, &r, 4, 0);
    for t in 1..=2400 {
        run.step();
        for (y, first) in [(0, 2), (1, 6), (2, 8)] {
            let stage = if t < first {
                0
            } else {
                (1 + (t - first) / 768).min(3)
            };
            assert_eq!(
                run.network().queries().object(Node { x: 0, y }),
                0xd100 + stage,
                "row {y}, tick {t}"
            );
        }
    }
}

#[test]
fn disabling_tools_during_work_preserves_the_paid_batch() {
    use Material::*;
    let (mut w, r) = flat();
    let mut s = fixture(8, 3);
    s.priorities.tools.fill(0);
    s.priorities.tools[Bow as usize - Tongs as usize] = 10;
    s.inventory.wares[Iron as usize] = 1;
    s.inventory.wares[Tongs as usize] = 1;
    let mut run = one_site(&mut w, &r, s, BuildingKind::Metalworks);
    for _ in 0..5000 {
        run.step();
        if run.logistics().unwrap().production_stats().used[Iron as usize] > 0 {
            break;
        }
    }
    let set = |up| Command::Adjust {
        player: 0,
        which: Priority::Tool(Bow),
        up,
    };
    assert_eq!(send(&mut run, set(false)), Outcome::Adjusted(Some(0)));
    run_for(&mut run, 1500);
    let p = run.logistics().unwrap().production_stats();
    assert_eq!(
        (p.tools, p.used[Iron as usize], p.used[Board as usize]),
        (0, 1, 1)
    );
    assert_eq!(send(&mut run, set(true)), Outcome::Adjusted(Some(10)));
    run_for(&mut run, 1000);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().stored[Bow as usize], 1);
    conserved(
        l,
        &[(Board, 3), (Stone, 2), (Iron, 1), (Bow, 0), (Tongs, 1)],
    );
}

#[test]
fn full_flag_exchanges_the_best_return_load_and_keeps_custody() {
    use crate::sim::GameplayRng;
    use Material::*;
    let (mut w, r) = flat();
    let mut s = fixture(1, 0);
    s.priorities.rank[Grain as usize] = 2;
    s.priorities.rank[Flour as usize] = 1;
    let (mut net, mut l) = Logistics::found(&mut w, &r, START, s).unwrap();
    let hq = l.depot.flag;
    l.edit(&mut net, 0, Edit::Begin(hq, Kind::Land)).unwrap();
    for _ in 0..4 {
        l.edit(&mut net, 0, Edit::Step(East)).unwrap();
    }
    let Change::Built { to, road } = l.edit(&mut net, 0, Edit::Finish).unwrap() else {
        panic!()
    };
    // A boarded-up remote flag with an outgoing queue of mixed priority.
    let mut seed = |from, target, m, house| {
        let id = l.reserve(m, target, house, 0);
        assert_eq!(l.requests.pop_back(), Some(id));
        assert!(l.put(&net, from, id));
        id
    };
    let incoming = seed(hq, to, Board, false);
    for _ in 0..6 {
        seed(to, hq, Grain, true);
    }
    let first = seed(to, hq, Flour, true);
    let second = seed(to, hq, Flour, true);
    let mut rng = GameplayRng::new(1);
    for t in 1..=500 {
        l.advance(&mut net, t, t as u16, &mut rng);
        if l.counts.exchanges == 1 {
            break;
        }
    }
    let carrier = l.workers().next().unwrap();
    assert_eq!(l.counts.exchanges, 1);
    // Only the ordinary pickup counted. An immediate swap adds no use.
    assert_eq!(net.road_age(road), Some(1));
    assert_eq!((carrier.node, carrier.cargo), (DEST, Some(first)));
    assert_eq!(l.wares[&first].location, Location::Carried(carrier.id));
    assert!(l.full(to));
    assert!(l.slots(to).contains(&Some(incoming)));
    assert!(l.slots(to).contains(&Some(second)));
    for t in l.tick + 1..=2500 {
        l.advance(&mut net, t, t as u16, &mut rng);
    }
    assert_eq!(l.production_stats().stored[Grain as usize], 6);
    assert_eq!(l.production_stats().stored[Flour as usize], 2);
    conserved(&l, &[(Board, 1), (Grain, 6), (Flour, 2)]);
}

#[test]
fn reset_is_scoped_to_the_selected_page_and_owner() {
    use Material::*;
    use Priority::*;
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 3, 0);
    let grain = Input(BuildingKind::PigFarm, Grain);
    let water = Input(BuildingKind::PigFarm, Water);
    let other = OtherInput(8, Water);
    for which in [grain, water, other, Tool(Axe)] {
        send(
            &mut run,
            Command::Adjust {
                player: 0,
                which,
                up: false,
            },
        );
    }
    let reset = |player, group| Command::ResetPriorities { player, group };
    assert_eq!(
        send(&mut run, reset(1, PriorityGroup::Grain)),
        Outcome::PrioritiesReset(false)
    );
    assert_eq!(
        send(&mut run, reset(0, PriorityGroup::Water)),
        Outcome::PrioritiesReset(true)
    );
    let priorities = run.logistics().unwrap().priorities();
    assert_eq!(priorities.get(water), Some(70));
    assert_eq!(priorities.get(other), Some(70));
    assert_eq!(priorities.get(grain), Some(60));
    assert_eq!(priorities.get(Tool(Axe)), Some(0));
    assert_eq!(priorities.get(OtherInput(255, Grain)), None);
    send(&mut run, reset(0, PriorityGroup::Tools));
    assert_eq!(
        run.logistics().unwrap().priorities().get(Tool(Axe)),
        Some(10)
    );
}

#[test]
fn mail_dry_well_retained_across_demolition_and_restoration() {
    let (mut w, r) = flat();
    let mut run = one_site(&mut w, &r, fixture(8, 2), BuildingKind::Well);
    run_for(&mut run, 6000);
    let at = DEST.adjacent(NorthWest);
    let m = run.logistics().unwrap().mailbox();
    assert_eq!(m.serial(), 1);
    assert_eq!(m.letters[0].notice, mail::Notice::DryWell);
    assert_eq!(m.letters[0].at, Some(at));
    assert!(m.fresh());
    let saved = m.clone();
    run = resume_copy(&run);
    assert_eq!(run.logistics().unwrap().mailbox(), &saved);
    run_for(&mut run, 1500);
    assert_eq!(run.logistics().unwrap().mailbox(), &saved);
    let when = run.simulation().ticks() + 1;
    run.schedule(
        Stamp {
            tick: when,
            sequence: 0,
        },
        Command::Manage(Manage::ReadMail(1)),
    )
    .unwrap();
    let mut twin = resume_copy(&run);
    assert_eq!(run.step(), twin.step());
    assert_eq!(run.checkpoint(), twin.checkpoint());
    assert!(!run.logistics().unwrap().mailbox().fresh());
    let id = run.logistics().unwrap().building_at(at).unwrap().flag;
    send(
        &mut run,
        Command::Demolish {
            at,
            entrance: id,
            remove_flag: false,
        },
    );
    assert!(run.logistics().unwrap().building_at(at).is_none());
    run = resume_copy(&run);
    assert_eq!(run.logistics().unwrap().mailbox().letters, saved.letters);
    let when = run.simulation().ticks() + 1;
    run.schedule(
        Stamp {
            tick: when,
            sequence: 1,
        },
        Command::Manage(Manage::DeleteMail(1)),
    )
    .unwrap();
    let mut twin = resume_copy(&run);
    assert_eq!(run.step(), twin.step());
    assert_eq!(run.checkpoint(), twin.checkpoint());
    assert!(run.logistics().unwrap().mailbox().letters.is_empty());
    assert_eq!(resume_copy(&run).logistics().unwrap().mailbox().serial(), 1);
}
