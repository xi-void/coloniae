use super::*;
use crate::{
    sim::replay::{Command, Outcome, Replay, Stamp},
    world::{Ground, Layer},
};
use Direction::*;
const START: Node = Node { x: 16, y: 16 };
const GATE: Node = Node { x: 16, y: 17 };
const DEST: Node = Node { x: 20, y: 17 };

fn fixture(helpers: u16, boards: u16) -> GoldStart {
    let mut stock = Inventory::default();
    stock.workers[HELPER] = helpers;
    stock.wares[BOARD] = boards;
    // Synthetic travel rates, independent of the installed table.
    GoldStart {
        inventory: stock,
        speeds: [[8; 4], [16; 4], [20; 4]],
    }
}
fn flat() -> (World, WorldRules) {
    (
        World::new(32, 32).unwrap(),
        WorldRules::uniform_fixture(Ground::Meadow),
    )
}
fn start<'a>(w: &'a mut World, r: &'a WorldRules, h: u16, b: u16) -> Replay<'a> {
    Replay::with_hq(w, r, START, fixture(h, b), 1234).unwrap()
}
fn send(run: &mut Replay, cmd: Command) -> Outcome {
    let tick = run.simulation().ticks() + 1;
    run.schedule(Stamp { tick, sequence: 0 }, cmd).unwrap();
    run.step()[0].outcome
}
fn edit(run: &mut Replay, e: Edit) -> Change {
    match send(run, Command::Build { player: 0, edit: e }) {
        Outcome::Build(Ok(change)) => change,
        other => panic!("{e:?} got {other:?}"),
    }
}
fn east(run: &mut Replay) -> RoadId {
    let home = run.logistics().unwrap().depot.flag;
    edit(run, Edit::Begin(home, Kind::Land));
    let mut end = Change::Preview(GATE);
    for _ in 0..4 {
        end = edit(run, Edit::Step(East));
    }
    if matches!(end, Change::Preview(_)) {
        end = edit(run, Edit::Finish);
    }
    let Change::Built { road, .. } = end else {
        panic!()
    };
    road
}
fn request(run: &mut Replay) -> WareId {
    let Outcome::Dispatch(Ok(id)) = send(
        run,
        Command::DispatchBoard {
            player: 0,
            to: DEST,
        },
    ) else {
        panic!()
    };
    id
}
fn check(run: &Replay, helpers: u64, boards: u64) {
    let l = run.logistics().unwrap();
    let stock = &l.depot.stock;
    let c = l.counts;
    assert_eq!(
        u64::from(stock.helpers()) + l.workers().filter(|w| !w.porter()).count() as u64 + c.trained,
        helpers + c.arrivals
    );
    assert_eq!(
        u64::from(stock.boards())
            + l.boards()
                .filter(|(_, b)| b.location != Location::Reserved)
                .count() as u64,
        boards
    );
    assert_eq!(
        c.delivered,
        l.boards().filter(|(_, b)| b.delivered.is_some()).count() as u64
    );
    let mut ids = BTreeSet::new();
    for (&flag, slots) in &l.slots {
        assert!(run.network().flag(flag).is_some());
        for (i, id) in slots.iter().enumerate() {
            if let Some(id) = id {
                assert!(ids.insert(*id));
                assert_eq!(
                    l.wares[id].location,
                    Location::Flag {
                        flag,
                        slot: i as u8
                    }
                );
            }
        }
    }
    for w in l.workers() {
        assert_eq!(w.owner, l.depot.owner);
        if let Some(m) = w.motion {
            assert_eq!(run.world().neighbour(m.from, m.direction), w.node);
            assert!(m.remaining > 0);
        }
        if let Some(id) = w.cargo {
            assert!(ids.insert(id));
            assert_eq!(l.wares[&id].location, Location::Carried(w.id));
        }
        if let Some(id) = w.pickup {
            assert_eq!(l.wares[&id].claimed_by, Some(w.id));
        }
    }
    for id in &l.requests {
        assert!(ids.insert(*id));
        assert_eq!(l.wares[id].location, Location::Reserved);
    }
    assert_eq!(ids.len(), l.wares.len());
    for (id, b) in l.boards() {
        assert_eq!(b.owner, l.depot.owner);
        if let Some(by) = b.claimed_by {
            assert_eq!(l.workers[&by].pickup, Some(id));
        }
    }
}
#[test]
fn hq_rule_claim_stub_footprint_and_protected_gate() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 2, 1);
    let l = run.logistics().unwrap();
    let f = l.depot.flag;
    assert_eq!(l.depot.land(), 271);
    assert_eq!(run.world().get(Layer::Territory, START), 0x8a);
    assert_eq!(
        run.world()
            .plane(Layer::Territory)
            .iter()
            .filter(|v| **v & 128 != 0)
            .count(),
        10
    );
    assert_eq!(run.world().owner(Node { x: 26, y: 16 }), None);
    assert!(run.world().border(Node { x: 25, y: 16 }));
    assert!(!run.world().border(Node { x: 24, y: 16 }));
    for d in [West, NorthWest, NorthEast] {
        assert!(run.network().queries().site(START.adjacent(d)).marked);
    }
    assert_eq!(run.network().road_byte(START), 0x44);
    assert_eq!(run.network().flag_at(GATE), Some(f));
    assert!(!run.network().queries().site(START).can_pass);
    assert_eq!(
        send(
            &mut run,
            Command::Build {
                player: 0,
                edit: Edit::RemoveFlag(f)
            }
        ),
        Outcome::Build(Err(Error::ProtectedFlag))
    );
    assert_eq!(run.network().counts(), (1, 0));
}
#[test]
fn invalid_sites_and_foreign_ring_do_not_partly_place() {
    let (mut w, r) = flat();
    w.plane_mut(Layer::Owner)[17 * 32 + 17] = 2;
    assert!(matches!(
        Replay::with_hq(&mut w, &r, START, fixture(2, 1), 12),
        Err(PlacementError::Occupied)
    ));
    assert_eq!(w.owner(START), None);
    assert_eq!(w.object(START), 0);
    w.plane_mut(Layer::Owner).fill(7);
    w.plane_mut(Layer::ObjectHigh)[16 * 32 + 16] = 0xc4;
    assert!(matches!(
        Replay::with_hq(&mut w, &r, START, fixture(2, 1), 12),
        Err(PlacementError::InvalidSite)
    ));
    assert_eq!(w.owner(GATE), None);
}
#[test]
fn road_order_waits_for_door_and_walks_out_once() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 1, 1);
    let road = east(&mut run);
    while run.simulation().ticks() < 14 {
        run.step();
    }
    assert_eq!(run.logistics().unwrap().depot.stock.helpers(), 1);
    run.step();
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.helpers(), 0);
    let w = l.workers().next().unwrap();
    assert_eq!(w.duty, Duty::Recruit(road));
    assert_eq!(w.motion.unwrap().from, START);
    assert_eq!(w.motion.unwrap().remaining, 242);
    for _ in 0..18 {
        run.step();
    }
    let w = run.logistics().unwrap().workers().next().unwrap();
    assert!(w.motion.is_none());
    assert_eq!(w.duty, Duty::Recruit(road));
    run.step();
    assert_eq!(
        run.logistics().unwrap().workers().next().unwrap().duty,
        Duty::Serve(road)
    );
    check(&run, 1, 1);
}
#[test]
fn no_stock_or_overbooking_wrong_owner_and_no_route() {
    for boards in 0..=1 {
        let (mut w, r) = flat();
        let mut run = start(&mut w, &r, 2, boards);
        let id = east(&mut run);
        assert_eq!(
            send(
                &mut run,
                Command::DispatchBoard {
                    player: 3,
                    to: DEST
                }
            ),
            Outcome::Dispatch(Err(DispatchError::WrongOwner))
        );
        if boards == 1 {
            edit(&mut run, Edit::RemoveRoad(id));
            assert_eq!(
                send(
                    &mut run,
                    Command::DispatchBoard {
                        player: 0,
                        to: DEST
                    }
                ),
                Outcome::Dispatch(Err(DispatchError::Unreachable))
            );
            east(&mut run);
            request(&mut run);
        }
        assert_eq!(
            send(
                &mut run,
                Command::DispatchBoard {
                    player: 0,
                    to: DEST
                }
            ),
            Outcome::Dispatch(Err(DispatchError::NoStock))
        );
        check(&run, 2, u64::from(boards));
    }
}
#[test]
fn no_helper_keeps_board_physical_until_a_real_recruit_arrives() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 0, 1);
    east(&mut run);
    let id = request(&mut run);
    while run.simulation().ticks() < 237 {
        run.step();
        check(&run, 0, 1);
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.counts.recruited, 0);
    assert!(l.workers.is_empty());
    assert_eq!(l.recruitment_wait, Some(Wait::NoHelper));
    assert_eq!(l.stalled(100).collect::<Vec<_>>(), [id]);
    assert!(matches!(l.wares[&id].location,Location::Flag{flag,..} if flag==l.depot.flag));
    run.step();
    assert_eq!(run.logistics().unwrap().depot.stock.helpers(), 1);
    for _ in 0..210 {
        run.step();
        check(&run, 0, 1);
    }
    let c = run.logistics().unwrap().counts;
    assert_eq!((c.arrivals, c.recruited, c.delivered), (1, 1, 1));
}
#[test]
fn removed_mid_carry_waits_on_exact_tile_and_reconnects_without_cloning() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 3, 1);
    let road = east(&mut run);
    let id = request(&mut run);
    for _ in 0..240 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| !w.porter() && w.cargo == Some(id) && w.motion.is_some())
        {
            break;
        }
    }
    let Location::Carried(by) = run.logistics().unwrap().wares[&id].location else {
        panic!()
    };
    let tile = run.logistics().unwrap().workers[&by].node;
    assert!(run.network().road_at(tile).is_some());
    edit(&mut run, Edit::RemoveRoad(road));
    for _ in 0..60 {
        run.step();
        check(&run, 3, 1);
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&by].node, tile);
    assert_eq!(l.workers[&by].waiting, Some(Wait::RemovedRoad));
    assert_eq!(l.wares[&id].location, Location::Carried(by));
    assert_eq!(l.counts.delivered, 0);
    assert_ne!(east(&mut run), road);
    for _ in 0..130 {
        run.step();
        check(&run, 3, 1);
    }
    let l = run.logistics().unwrap();
    assert_eq!((l.counts.delivered, l.counts.recruited), (1, 1));
}
#[test]
fn cancellation_before_and_after_leaving_hq() {
    for leave in [false, true] {
        let (mut w, r) = flat();
        let mut run = start(&mut w, &r, 1, 1);
        let road = east(&mut run);
        if leave {
            while run.simulation().ticks() < 16 {
                run.step();
            }
        }
        edit(&mut run, Edit::RemoveRoad(road));
        for _ in 0..100 {
            run.step();
            check(&run, 1, 1);
        }
        let l = run.logistics().unwrap();
        assert_eq!(l.counts.recruited, u64::from(leave));
        assert_eq!(l.counts.returned, u64::from(leave));
        assert_eq!(l.depot.stock.helpers(), 1);
    }
}
#[test]
fn full_destination_preserves_all_slots_and_ninth_board_on_carrier() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 2, 9);
    east(&mut run);
    let ids = (0..9).map(|_| request(&mut run)).collect::<Vec<_>>();
    for _ in 0..2000 {
        run.step();
        check(&run, 2, 9);
    }
    let dest = run.network().flag_at(DEST).unwrap();
    let l = run.logistics().unwrap();
    assert_eq!(l.counts.delivered, 8);
    assert_eq!(l.slots(dest).map(Option::unwrap), ids[..8]);
    assert!(l.counts.blocked > 0);
    assert!(l
        .workers()
        .any(|w| w.waiting == Some(Wait::FullFlag) && w.cargo == Some(ids[8])));
    assert_eq!(
        send(
            &mut run,
            Command::Build {
                player: 0,
                edit: Edit::RemoveFlag(dest)
            }
        ),
        Outcome::Build(Err(Error::ProtectedFlag))
    );
}
#[test]
fn reproducible_two_road_handoff_and_replenishment() {
    let (mut w, r) = flat();
    let (mut other, _) = flat();
    let mut a = start(&mut w, &r, 2, 1);
    let mut b = start(&mut other, &r, 2, 1);
    schedule_delivery(&mut a).unwrap();
    schedule_delivery(&mut b).unwrap();
    for _ in 0..600 {
        assert_eq!(a.step(), b.step());
        check(&a, 2, 1);
        assert_eq!(a.checkpoint(), b.checkpoint());
    }
    let c = a.logistics().unwrap().counts;
    assert_eq!(
        (c.recruited, c.pickups, c.handoffs, c.delivered),
        (2, 2, 1, 1)
    );
}

#[test]
fn reverse_construction_walks_to_the_requested_end_before_serving() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 1, 0);
    let Change::Placed(f) = edit(&mut run, Edit::Place(DEST)) else {
        panic!()
    };
    edit(&mut run, Edit::Begin(f, Kind::Land));
    for _ in 0..4 {
        edit(&mut run, Edit::Step(West));
    }
    let mut steps = Vec::new();
    for _ in 0..160 {
        run.step();
        check(&run, 1, 0);
        if let Some(w) = run.logistics().unwrap().workers().next() {
            if matches!(w.duty, Duty::Serve(_)) {
                assert_eq!(w.node, DEST);
                assert_eq!(steps, [16, 17, 18, 19, 20]);
                return;
            }
            if steps.last() != Some(&w.node.x) {
                steps.push(w.node.x);
            }
        }
    }
    panic!("worker never reached the requested end")
}

#[test]
fn pickup_survives_unrelated_edits_but_releases_on_disconnect() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 2, 1);
    let road = east(&mut run);
    let id = request(&mut run);
    for _ in 0..200 {
        run.step();
        if run.logistics().unwrap().wares[&id].claimed_by.is_some() {
            break;
        }
    }
    let by = run.logistics().unwrap().wares[&id].claimed_by.unwrap();
    edit(&mut run, Edit::Place(Node { x: 12, y: 17 }));
    assert_eq!(run.logistics().unwrap().wares[&id].claimed_by, Some(by));
    edit(&mut run, Edit::RemoveRoad(road));
    for _ in 0..40 {
        run.step();
        check(&run, 2, 1);
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.wares[&id].claimed_by, None);
    assert_eq!(l.slots(l.depot.flag)[0], Some(id));
    east(&mut run);
    for _ in 0..220 {
        run.step();
        check(&run, 2, 1);
    }
    assert_eq!(run.logistics().unwrap().counts.delivered, 1);
}

#[test]
fn helper_cap_does_not_destroy_above_cap_starting_stock() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 104, 0);
    for _ in 0..500 {
        run.step();
        check(&run, 104, 0);
    }
    assert_eq!(run.logistics().unwrap().depot.stock.helpers(), 104);
}

#[test]
fn rapid_rebuild_during_a_step_keeps_the_same_carrier() {
    // Change the request phase to exercise order passes during a step.
    for offset in 0..4 {
        let (mut w, r) = flat();
        let mut run = start(&mut w, &r, 3, 1);
        let road = east(&mut run);
        for _ in 0..offset * 16 {
            run.step();
        }
        let id = request(&mut run);
        for _ in 0..250 {
            run.step();
            if run
                .logistics()
                .unwrap()
                .workers()
                .any(|w| w.cargo == Some(id) && !w.porter() && w.motion.is_some())
            {
                break;
            }
        }
        let Location::Carried(by) = run.logistics().unwrap().wares[&id].location else {
            panic!()
        };
        edit(&mut run, Edit::RemoveRoad(road));
        let rebuilt = east(&mut run);
        for _ in 0..145 {
            run.step();
            check(&run, 3, 1);
        }
        let l = run.logistics().unwrap();
        assert_eq!(l.staff[&rebuilt], Some(by));
        assert_eq!((l.counts.recruited, l.counts.delivered), (1, 1));
    }
}

#[test]
fn cancelled_recruit_walks_home_on_the_remaining_approach() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 2, 1);
    schedule_delivery(&mut run).unwrap();
    while run.simulation().ticks() < 67 {
        run.step();
    }
    let recruit = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| matches!(w.duty, Duty::Recruit(_)))
        .unwrap();
    let Duty::Recruit(road) = recruit.duty else {
        panic!()
    };
    assert!(recruit.motion.is_some() && run.network().road_at(recruit.node).is_some());
    edit(&mut run, Edit::RemoveRoad(road));
    for _ in 0..130 {
        run.step();
        check(&run, 2, 1);
    }
    let l = run.logistics().unwrap();
    assert_eq!((l.counts.returned, l.counts.dispatched), (1, 0));
    assert_eq!(l.depot.stock.helpers(), 1);
    assert_eq!(l.workers().count(), 1);
}
