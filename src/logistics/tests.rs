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
        priorities: Priorities::new([10; 12], [70; 32], [0; 31]),
        scripts: crate::assets::Scripts::fixture().into(),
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
    // Include assigned road staff and held loads exactly once, even
    // during the transition from a store reservation to a porter.
    let totals = run.overview();
    assert_eq!(u64::from(totals.wares[BOARD]), boards);
    assert_eq!(
        totals.workers.iter().copied().sum::<u32>(),
        stock.workers().iter().copied().map(u32::from).sum::<u32>()
            + l.workers().filter(|w| !w.porter()).count() as u32
    );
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

mod timber {
    use super::*;
    const TREE: Node = Node { x: 12, y: 18 };
    const CUT: Node = Node { x: 15, y: 18 };
    const MILL: Node = Node { x: 18, y: 18 };
    fn plant(w: &mut World, p: Node, object: u16) {
        let index = (p.x + p.y * w.width()) as usize;
        let [lo, hi] = object.to_le_bytes();
        w.plane_mut(Layer::ObjectHigh)[index] = hi;
        w.plane_mut(Layer::ObjectLow)[index] = lo;
    }
    fn stock() -> GoldStart {
        let mut s = fixture(4, 4);
        s.inventory.wares[2] = 2;
        for job in [Job::Builder, Job::Leveler, Job::Woodcutter, Job::Carpenter] {
            s.inventory.workers[job as usize] = 1;
        }
        s
    }
    fn chain<'a>(w: &'a mut World, r: &'a WorldRules, s: GoldStart) -> Replay<'a> {
        let mut run = Replay::with_hq(w, r, START, s, 1234).unwrap();
        schedule_timber(&mut run).unwrap();
        run
    }
    fn valid(run: &mut Replay) {
        for c in run.step() {
            assert!(
                matches!(c.outcome, Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))),
                "{c:?}"
            );
        }
    }
    fn balance(run: &Replay, initial: [u64; 3]) {
        conservation(run, initial, 8);
    }
    fn conservation(run: &Replay, initial: [u64; 3], workers: u64) {
        let l = run.logistics().unwrap();
        l.works.check_demand();
        let e = l.economy();
        let mut goods = [0u64; 3];
        let mut active = BTreeSet::new();
        for (i, total) in goods.iter_mut().enumerate() {
            *total = u64::from(l.depot.stock.wares[i]);
        }
        for (id, load) in l.wares() {
            assert_eq!(load.owner, 0);
            match load.location {
                Location::Reserved => {
                    assert!(l.requests.contains(&id));
                    continue;
                }
                Location::Flag { flag, slot } => assert_eq!(l.slots(flag)[slot as usize], Some(id)),
                Location::Carried(w) => assert_eq!(l.workers[&w].cargo, Some(id)),
            }
            goods[load.material as usize] += 1;
        }
        for (&f, slots) in &l.slots {
            for id in slots.iter().flatten() {
                assert!(active.insert(*id));
                assert!(matches!(l.wares[id].location,Location::Flag{flag,..} if flag==f));
            }
        }
        for w in l.workers() {
            if let Some(id) = w.cargo {
                assert!(active.insert(id));
            }
            if let Some(step) = w.motion {
                assert_eq!(run.world().neighbour(step.from, step.direction), w.node)
            }
        }
        for b in l.buildings() {
            if let Some(id) = b.assigned {
                assert!(matches!(l.workers[&id].duty,Duty::Workplace(f,_) if f==b.flag));
            }
            for (i, total) in goods.iter_mut().enumerate() {
                *total += u64::from(b.stock[i]);
                assert_eq!(usize::from(b.inbound[i]),l.wares().filter(|(_,w)|w.to_building && w.target==b.flag && w.material as usize==i && !matches!(w.location,Location::Carried(id) if matches!(l.workers[&id].duty,Duty::Workplace(..)))).count());
            }
            assert!(b.inbound[0] + b.stock[0] <= 6);
            goods[1] += u64::from(b.pending_board());
        }
        assert_eq!(
            goods,
            [
                initial[0] + e.felled - e.logs_used,
                initial[1] + e.sawn - e.boards_used,
                initial[2] - e.stones_used
            ]
        );
        let total = l.workers().filter(|w| !w.porter()).count() as u64
            + l.depot
                .stock
                .workers
                .iter()
                .copied()
                .map(u64::from)
                .sum::<u64>();
        assert_eq!(total, workers + l.counts.arrivals);
    }
    #[test]
    fn exact_minimum_inputs_and_one_real_tree_across_frame_wrap() {
        let (mut w, r) = flat();
        let (mut twin, _) = flat();
        for world in [&mut w, &mut twin] {
            plant(world, TREE, 0xc430);
            plant(world, Node { x: 13, y: 18 }, 0xc570); // non-timber kind 5
            plant(world, Node { x: 13, y: 19 }, 0xc560); // immature non-timber tree, matures during the run
            plant(world, Node { x: 13, y: 20 }, 0xc438); // already falling
        }
        let mut a = chain(&mut w, &r, stock());
        let mut b = chain(&mut twin, &r, stock());
        let mut start = None;
        let mut carried = false;
        for tick in 1..=12_000 {
            valid(&mut a);
            valid(&mut b);
            balance(&a, [0, 4, 2]);
            assert_eq!(a.checkpoint(), b.checkpoint());
            let l = a.logistics().unwrap();
            let e = l.economy();
            if e.logs_used == 1 && start.is_none() {
                start = Some(tick);
            }
            if e.sawn == 1 {
                assert!(tick >= start.unwrap() + 5 * 48);
            }
            carried |= l
                .workers()
                .any(|w| w.job == Job::Woodcutter && w.cargo.is_some());
        }
        let l = a.logistics().unwrap();
        let e = l.economy();
        assert_eq!((e.felled, e.sawn, e.fresh_stored, e.leveled), (1, 1, 1, 0));
        assert!(carried);
        assert_eq!(e.first_return.unwrap().1, TREE);
        assert_eq!(a.network().queries().object(TREE), 0);
        assert_eq!(l.building_at(CUT).unwrap().blocked, Some(Blocker::NoTrees));
        assert_eq!(
            l.building_at(MILL).unwrap().blocked,
            Some(Blocker::Missing(Material::Log))
        );
        assert_eq!(&l.depot.stock.wares[..3], &[0, 1, 0]);
        assert_eq!(l.depot.stock.workers[Job::Builder as usize], 1);
    }
    #[test]
    fn leveler_surveys_seven_nodes_before_construction_and_returns() {
        let (mut w, r) = flat();
        let n = MILL.adjacent(East);
        w.plane_mut(Layer::Height)[(n.x + n.y * 32) as usize] = 2;
        let mut run = chain(&mut w, &r, stock());
        for _ in 0..4000 {
            valid(&mut run);
            balance(&run, [0, 4, 2]);
            if let Some(b) = run.logistics().unwrap().building_at(MILL) {
                if b.stage == Stage::Leveling {
                    assert_eq!((b.built, b.stock, b.inbound), ([0; 3], [0; 31], [0; 31]));
                }
            }
        }
        let l = run.logistics().unwrap();
        assert_eq!(l.economy().leveled, 1);
        assert_eq!(l.depot.stock.workers[20], 1);
        assert_eq!(run.world().elevation(n), 2);
        assert_eq!(run.network().queries().slope(MILL), 0);
        assert_eq!(l.building_at(MILL).unwrap().stage, Stage::Ready);
    }
    #[test]
    fn tools_and_missing_materials_cannot_be_bypassed() {
        for tool in [false, true] {
            let (mut w, r) = flat();
            let mut s = stock();
            s.inventory.workers[19] = 0;
            s.inventory.wares[20] = tool as u16;
            s.inventory.wares[2] = 1;
            let mut run = chain(&mut w, &r, s);
            for _ in 0..4600 {
                valid(&mut run);
            }
            let l = run.logistics().unwrap();
            assert_eq!(l.economy().converted, u64::from(tool));
            assert_eq!(l.depot.stock.wares[20], 0);
            assert_eq!(l.economy().built, u64::from(tool));
            assert_eq!(
                l.building_at(MILL).unwrap().blocked,
                Some(if tool {
                    Blocker::Missing(Material::Stone)
                } else {
                    Blocker::NoWorker(Job::Builder)
                })
            );
        }
    }

    #[test]
    fn disconnected_mill_holds_output_at_flag_then_returns_the_same_board() {
        let (mut w, r) = flat();
        plant(&mut w, TREE, 0xc430);
        let mut run = chain(&mut w, &r, stock());
        for _ in 0..6000 {
            valid(&mut run);
            if run.logistics().unwrap().economy().logs_used == 1 {
                break;
            }
        }
        let f = run.logistics().unwrap().building_at(CUT).unwrap().flag;
        let road = run.network().flag(f).unwrap().exits[East as usize].unwrap();
        edit(&mut run, Edit::RemoveRoad(road));
        for _ in 0..450 {
            valid(&mut run);
            balance(&run, [0, 4, 2]);
        }
        let l = run.logistics().unwrap();
        let b = l.building_at(MILL).unwrap();
        let id = l
            .wares()
            .find_map(|(id, v)| {
                (v.material == Material::Board
                    && v.target == FlagId::UNASSIGNED
                    && matches!(v.location, Location::Flag { flag, .. } if flag == b.flag))
                .then_some(id)
            })
            .expect("disconnected output waits at the mill flag");
        assert_eq!(l.ware(id).unwrap().tree, Some(TREE));
        assert_eq!(l.depot.stock.boards(), 0);
        edit(&mut run, Edit::Begin(f, Kind::Land));
        for _ in 0..3 {
            edit(&mut run, Edit::Step(East));
        }
        for _ in 0..1000 {
            valid(&mut run);
            balance(&run, [0, 4, 2]);
        }
        let e = run.logistics().unwrap().economy();
        assert_eq!(e.first_return.unwrap().2, id);
        assert_eq!(e.fresh_stored, 1);
    }

    #[test]
    fn clustered_cancellation_and_demand() {
        use std::time::Instant;
        let (mut w, r) = flat();
        for y in 22..=24 {
            for x in 10..=22 {
                plant(&mut w, Node { x, y }, 0xc430);
            }
        }
        let mut supplies = fixture(35, 24);
        supplies.inventory.wares[2] = 12;
        for job in [Job::Builder, Job::Woodcutter, Job::Carpenter] {
            supplies.inventory.workers[job as usize] = 10;
        }
        let mut run = Replay::with_hq(&mut w, &r, START, supplies, 1234).unwrap();
        let grid = || {
            (17..=21)
                .step_by(2)
                .flat_map(|y| (12..=20).step_by(2).map(move |x| Node { x, y }))
        };
        for n in grid().filter(|&n| n != GATE) {
            edit(&mut run, Edit::Place(n));
        }
        let mut lines = Vec::new();
        for n in grid() {
            if n.x < 20 {
                lines.push((n, [East, East]));
            }
            if n.y < 21 {
                lines.push((n, [SouthEast, SouthWest]));
            }
        }
        let link = |run: &mut Replay, n, dirs: [Direction; 2]| {
            let flag = run.network().flag_at(n).unwrap();
            edit(run, Edit::Begin(flag, Kind::Land));
            edit(run, Edit::Step(dirs[0]));
            let Change::Built { road, .. } = edit(run, Edit::Step(dirs[1])) else {
                panic!()
            };
            road
        };
        let roads: Vec<_> = lines.iter().map(|&(n, d)| link(&mut run, n, d)).collect();
        assert_eq!(run.network().counts(), (15, 22));
        for n in grid().filter(|n| n.y > 17) {
            let at = n.adjacent(NorthWest);
            let kind = if n.y == 21 {
                BuildingKind::Woodcutter
            } else {
                BuildingKind::Sawmill
            };
            assert!(
                matches!(
                    send(
                        &mut run,
                        Command::Found {
                            player: 0,
                            at,
                            kind
                        }
                    ),
                    Outcome::Found(Ok(_))
                ),
                "{n:?}"
            );
        }
        // Cut the entire connected grid in one tick with a pickup pending.
        for _ in 0..3500 {
            valid(&mut run);
            if run
                .logistics()
                .unwrap()
                .wares()
                .any(|(_, w)| w.claimed_by.is_some())
            {
                break;
            }
        }
        let tick = run.simulation().ticks() + 1;
        for (i, &id) in roads.iter().enumerate() {
            run.schedule(
                Stamp {
                    tick,
                    sequence: i as u32,
                },
                Command::Build {
                    player: 0,
                    edit: Edit::RemoveRoad(id),
                },
            )
            .unwrap();
        }
        let start = Instant::now();
        valid(&mut run);
        let cancel = start.elapsed();
        assert_eq!(run.network().counts(), (15, 0));
        assert!(run.logistics().unwrap().economy().lost_claims > 0);
        conservation(&run, [0, 24, 12], 65);
        for (n, d) in lines {
            link(&mut run, n, d);
        }
        let mut sample = Vec::new();
        let mut search = Vec::new();
        for i in 0..12000 {
            let before = run.logistics().unwrap().economy().route_checks;
            let start = Instant::now();
            let trace = run.step();
            let dt = start.elapsed().as_nanos();
            assert!(trace.is_empty());
            sample.push(dt);
            if run.logistics().unwrap().economy().route_checks > before {
                search.push(dt);
            }
            if i % 48 == 0 {
                conservation(&run, [0, 24, 12], 65);
            }
        }
        let e = run.logistics().unwrap().economy();
        assert_eq!(e.built, 10, "{e:?}");
        assert_eq!(
            (e.felled, e.logs_used, e.sawn, e.fresh_stored),
            (39, 39, 39, 39)
        );
        sample.sort_unstable();
        search.sort_unstable();
        println!(
            "timber-grid-v1 seed=1234 flags=15 roads=22 sites=10 cancel_ns={} median_ns={} p95_ns={} demand_ticks={} demand_median_ns={} {e:?}",
            cancel.as_nanos(), sample[6000], sample[11400], search.len(), search[search.len()/2]
        );
        conservation(&run, [0, 24, 12], 65);
    }

    #[test]
    fn illegal_sites_are_atomic_and_entrance_is_protected() {
        let (mut w, r) = flat();
        let mut run = start(&mut w, &r, 1, 0);
        for (player, at) in [(1, CUT), (0, START), (0, Node { x: 0, y: 0 })] {
            assert!(matches!(
                send(
                    &mut run,
                    Command::Found {
                        player,
                        at,
                        kind: BuildingKind::Sawmill
                    }
                ),
                Outcome::Found(Err(_))
            ));
            assert_eq!(run.network().counts(), (1, 0));
        }
        let Outcome::Found(Ok(f)) = send(
            &mut run,
            Command::Found {
                player: 0,
                at: CUT,
                kind: BuildingKind::Woodcutter,
            },
        ) else {
            panic!()
        };
        assert_eq!(run.network().road_byte(CUT), 0x44);
        assert!(!run.network().queries().site(CUT).can_pass);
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
        for _ in 0..80 {
            run.step();
        }
        assert_eq!(
            run.logistics().unwrap().building(f).unwrap().blocked,
            Some(Blocker::NoWorker(Job::Builder))
        );
    }
}

mod economy;
mod scale;

mod buildings;
mod dispatch;
mod opening;
#[cfg(target_os = "linux")]
mod replenishment;

fn resume_copy<'a>(run: &Replay<'a>) -> Replay<'a> {
    use crate::sim::replay::save::{Save, Scenario};
    let bytes = Save::capture(run, "test.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let result = Save::decode(&bytes)
        .unwrap()
        .resume(run)
        .unwrap_or_else(|e| panic!("resume tick {}: {e}", run.simulation().ticks()));
    assert_eq!(run.checkpoint(), result.checkpoint());
    result
}

#[test]
fn native_saves_preserve_full_flags_disconnected_routes_drafts_and_worker_motion() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 3, 9);
    let road = east(&mut run);
    for _ in 0..9 {
        request(&mut run);
    }
    let mut carried = false;
    for _ in 0..2000 {
        run.step();
        if !carried
            && run
                .logistics()
                .unwrap()
                .workers()
                .any(|a| !a.porter() && a.cargo.is_some() && a.motion.is_some())
        {
            carried = true;
            let mut restored = resume_copy(&run);
            for _ in 0..18 {
                assert_eq!(run.step(), restored.step());
            }
            assert_eq!(run.checkpoint(), restored.checkpoint());
        }
    }
    assert!(carried);
    assert_eq!(run.logistics().unwrap().counts.delivered, 8);
    let mut other = resume_copy(&run);
    for item in [
        Edit::RemoveRoad(road),
        Edit::Begin(run.network().flag_at(GATE).unwrap(), Kind::Land),
        Edit::Step(East),
        Edit::Step(East),
        Edit::Step(East),
        Edit::Step(East),
    ] {
        assert_eq!(edit(&mut run, item), edit(&mut other, item));
        for _ in 0..50 {
            assert_eq!(run.step(), other.step());
        }
        assert_eq!(run.checkpoint(), other.checkpoint());
        other = resume_copy(&other);
    }
    assert_eq!(run.logistics().unwrap().counts.delivered, 8);
}

#[test]
fn native_rejects_dangling_carriers_and_wares() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 3, 1);
    let road = east(&mut run);
    let id = request(&mut run);
    for _ in 0..75 {
        run.step();
    }
    let original = run.logistics().unwrap();
    let valid = |l: &Logistics| l.validate(run.network(), run.simulation().ticks());
    valid(original).unwrap();
    let mut bad = original.clone();
    bad.staff.insert(road, Some(WorkerId(u64::MAX)));
    assert!(valid(&bad).is_err());
    let mut bad = original.clone();
    bad.wares.get_mut(&id).unwrap().location = Location::Carried(WorkerId(u64::MAX));
    assert!(valid(&bad).is_err());
    let mut bad = original.clone();
    bad.requests.extend([id, id]);
    assert!(valid(&bad).is_err());
}

#[test]
fn a_moving_animal_keeps_its_identity_through_rest_and_resume() {
    let (mut w, r) = flat();
    w.animals.push((Node { x: 0, y: 0 }, 3));
    let mut run = start(&mut w, &r, 2, 0);
    let mut twin = resume_copy(&run);
    let mut positions = BTreeSet::new();
    let mut rested = false;
    for tick in 1..=1100 {
        assert_eq!(run.step(), twin.step());
        let (id, a) = run.logistics().unwrap().wildlife().next().unwrap();
        assert_eq!((id, a.kind), (0, 3));
        positions.insert(a.node);
        if let Some(m) = a.motion {
            assert_eq!(run.world().neighbour(m.from, m.direction), a.node);
            assert!(m.remaining > 0 && a.rest == 0);
        }
        rested |= a.rest > 0;
        if tick % 67 == 1 {
            twin = resume_copy(&run);
        }
        assert!(run.checkpoint() == twin.checkpoint());
    }
    assert!(positions.len() > 6 && rested);
}
mod waterways;

#[test]
fn polar_bear_uses_any_snow_at_destination_and_never_takes_a_land_fallback() {
    let (mut w, mut r) = flat();
    let from = Node { x: 0, y: 0 };
    let to = w.neighbour(from, East);
    // Exactly one neighbour touches this triangle. The common edge
    // itself is meadow, and a normal walker cannot enter the destination.
    r.grounds[1] = Ground::Snow;
    w.plane_mut(Layer::Right)[1] = 1;
    w.animals.push((from, 0));
    let mut stock = fixture(2, 0);
    std::sync::Arc::make_mut(&mut stock.scripts).animal_gait[0] = (0, 2);
    let mut run = Replay::with_hq(&mut w, &r, START, stock, 1234).unwrap();
    assert!(!run.network().queries().can_pass(to));
    run.step();
    let (_, a) = run.logistics().unwrap().wildlife().next().unwrap();
    assert_eq!((a.node, a.facing, a.motion.unwrap().speed), (to, East, 8));
    let mut twin = resume_copy(&run);
    for _ in 0..31 {
        run.step();
        twin.step();
    }
    let (_, a) = run.logistics().unwrap().wildlife().next().unwrap();
    assert!(a.motion.is_none());
    assert_eq!(a.frame, 31);
    assert_eq!(run.checkpoint(), twin.checkpoint());

    let (mut w, r) = flat();
    w.animals.push((from, 0));
    let mut run = start(&mut w, &r, 2, 0);
    run.step();
    assert_eq!(run.logistics().unwrap().wildlife().count(), 0);
    resume_copy(&run);
}

#[test]
fn editor_rabbits_roll_in_file_order_even_with_duplicates_and_restore_without_rerolling() {
    let (mut w, r) = flat();
    let a = Node { x: 4, y: 3 };
    let b = Node { x: 1, y: 2 };
    w.animals.extend([(a, 3), (a, 1), (b, 1), (a, 1)]);
    let run = start(&mut w, &r, 2, 0);
    let l = run.logistics().unwrap();
    // Seed 1234 starts with an even draw, then an odd draw.
    assert_eq!(l.works.animals[&a], [3, 2, 2]);
    assert_eq!(l.works.animals[&b], [1]);
    assert_eq!(run.world().animals[1], (a, 1));
    resume_copy(&run);
}
