use super::economy::conserved;
use super::*;
use BuildingKind::*;
use Material::*;

mod academy;
mod ammunition;
mod forest;
mod inputs;
mod management;

const SITE: Node = Node { x: 22, y: 16 };
const TARGET: Node = Node { x: 25, y: 16 };
fn supplied(k: BuildingKind) -> GoldStart {
    let mut s = fixture(12, 12);
    s.inventory.wares[Stone as usize] = 12;
    s.inventory.workers[Job::Builder as usize] = 1;
    s.inventory.workers[k.job() as usize] += 1;
    s
}
fn link(run: &mut Replay, at: Node, steps: u8) -> FlagId {
    let source = run.network().flag_at(at).unwrap();
    edit(run, Edit::Begin(source, Kind::Land));
    let mut end = Change::Preview(at);
    for _ in 0..steps {
        end = edit(run, Edit::Step(East));
    }
    if matches!(end, Change::Preview(_)) {
        edit(run, Edit::Finish);
    }
    run.network()
        .flag_at(Node {
            x: at.x + i32::from(steps),
            y: at.y,
        })
        .unwrap()
}
fn build(run: &mut Replay, at: Node, kind: BuildingKind) -> FlagId {
    let o = send(
        run,
        Command::Found {
            player: 0,
            at,
            kind,
        },
    );
    let Outcome::Found(Ok(flag)) = o else {
        panic!("{kind:?} {o:?}")
    };
    flag
}
fn single<'a>(w: &'a mut World, r: &'a WorldRules, s: GoldStart, k: BuildingKind) -> Replay<'a> {
    let mut run = Replay::with_hq(w, r, START, s, 1234).unwrap();
    let f = link(&mut run, GATE, 6);
    assert_eq!(build(&mut run, SITE, k), f);
    run
}
fn advance(run: &mut Replay, n: usize) {
    for _ in 0..n {
        assert!(run.step().is_empty());
    }
    run.logistics().unwrap().works.check_demand();
}
fn set(w: &mut World, n: Node, obj: u16) {
    let idx = (n.x + n.y * w.width()) as usize;
    let [lo, hi] = obj.to_le_bytes();
    w.plane_mut(Layer::ObjectHigh)[idx] = hi;
    w.plane_mut(Layer::ObjectLow)[idx] = lo;
}

#[test]
fn ring_spacing_and_harbor_mark_are_authoritative() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 12, 12);
    let at = DEST.adjacent(NorthWest);
    for (n, k) in [(at, Barracks), (SITE, Harbor)] {
        assert_eq!(
            send(
                &mut run,
                Command::Found {
                    player: 0,
                    at: n,
                    kind: k
                }
            ),
            Outcome::Found(Err(SiteError::InvalidSite))
        );
    }
    build(&mut run, SITE, Barracks);
    let at = SITE.adjacent(West).adjacent(West);
    assert!(matches!(
        send(
            &mut run,
            Command::Found {
                player: 0,
                at,
                kind: Guardhouse
            }
        ),
        Outcome::Found(Err(_))
    ));
    assert_eq!(run.logistics().unwrap().buildings().count(), 1);
}

fn enable_post_coins(run: &mut Replay) {
    for _ in 0..15_000 {
        let l = run.logistics().unwrap();
        let b = l.building_at(SITE).unwrap();
        if b.stage == Stage::Ready {
            let f = b.flag;
            assert!(!l.management().coins(f));
            assert_eq!(
                send(run, Command::Manage(Manage::Coins(f, true))),
                Outcome::Campaign(Ok(()))
            );
            return;
        }
        run.step();
    }
    panic!("post never completed");
}

#[test]
fn promotions_require_a_real_private_and_coins() {
    for k in [Barracks, Guardhouse, Watchtower, Fortress] {
        let (mut w, r) = flat();
        let mut s = supplied(k);
        s.inventory.wares[Coin as usize] = 4;
        let mut run = single(&mut w, &r, s, k);
        enable_post_coins(&mut run);
        advance(&mut run, 20000);
        run = resume_copy(&run);
        let l = run.logistics().unwrap();
        let b = l.building_at(SITE).unwrap();
        assert_eq!(l.resident(b), Some(Job::General), "{k:?}: {b:?}");
        assert_eq!(l.production_stats().promotions, 4);
        assert_eq!(l.mailbox().serial(), 1);
        assert_eq!(l.mailbox().letters[0].notice, mail::Notice::Occupied);
        assert!(l.sight_at(SITE));
        let expanded = Node { x: 27, y: 16 };
        assert_eq!(run.world().owner(expanded), None);
        assert_eq!(run.network().queries().owner(expanded), Some(0));
        assert!(run.network().queries().site(expanded).can_flag);
        conserved(l, &[(Coin, 4), (Board, 12), (Stone, 12)]);
    }
    let (mut w, r) = flat();
    let mut s = supplied(Barracks);
    s.inventory.workers[Job::Private as usize] = 0;
    let mut run = single(&mut w, &r, s, Barracks);
    advance(&mut run, 4000);
    let b = run.logistics().unwrap().building_at(SITE).unwrap();
    assert_eq!(b.blocked, Some(Blocker::NoWorker(Job::Private)));
    assert!(!b.staffed());
}

#[test]
fn scout_reveals_from_the_lookout_and_artillery_preserves_ammunition() {
    for k in [Lookout, Catapult] {
        let (mut w, r) = flat();
        let mut run = single(&mut w, &r, supplied(k), k);
        advance(&mut run, 10000);
        let l = run.logistics().unwrap();
        let b = l.building_at(SITE).unwrap();
        assert!(b.staffed());
        if k == Lookout {
            assert!(l.sight_at(Node { x: 4, y: 16 }));
            assert_eq!(l.resident(b), Some(Job::Scout));
            assert_eq!(l.mailbox().serial(), 1);
            assert_eq!(l.mailbox().letters[0].notice, mail::Notice::Lookout);
        } else {
            assert_eq!(b.blocked, Some(Blocker::NoTarget));
            assert_eq!(b.stock[Stone as usize], 4);
            assert_eq!(l.production_stats().used[Stone as usize], 0);
        }
        conserved(l, &[(Board, 12), (Stone, 12)]);
    }
}

#[test]
fn armory_alternates_and_all_workshops_pay_for_output() {
    for (k, a, b, products) in [
        (Armory, Iron, Some(Coal), vec![Shield, Sword, Shield, Sword]),
        (Mint, Gold, Some(Coal), vec![Coin; 4]),
        (Brewery, Grain, Some(Water), vec![Beer; 4]),
        (Shipyard, Board, None, vec![Boat; 4]),
    ] {
        let (mut w, r) = flat();
        let mut s = supplied(k);
        s.inventory.wares[a as usize] = 4 + u16::from(k.cost(a));
        if let Some(b) = b {
            s.inventory.wares[b as usize] = 4;
        }
        let mut run = single(&mut w, &r, s, k);
        let mut made = Vec::new();
        let mut prev = None;
        for _ in 0..13000 {
            run.step();
            let now = run
                .logistics()
                .unwrap()
                .building_at(SITE)
                .unwrap()
                .pending_output();
            if let Some(m) = now.filter(|_| prev.is_none()) {
                made.push(m);
            }
            prev = now;
        }
        let l = run.logistics().unwrap();
        assert_eq!(made, products, "{k:?}");
        assert_eq!(l.production_stats().used[a as usize], 4);
        if let Some(b) = b {
            assert_eq!(l.production_stats().used[b as usize], 4);
        }
        for m in products {
            conserved(l, &[(m, 0)]);
        }
        l.works.check_demand();
    }
}

#[test]
fn forester_reaches_all_three_rear_nodes_across_a_save() {
    let (mut w, r) = flat();
    let rear = [West, NorthWest, NorthEast].map(|d| w.neighbour(SITE, d));
    // Restrict the search to these three sites without impeding the walk.
    for n in rear.into_iter().chain([SITE]) {
        let index = (n.y * w.width() + n.x) as usize;
        w.plane_mut(Layer::Continent)[index] = 1;
    }
    let mut run = single(&mut w, &r, supplied(Forester), Forester);
    for _ in 0..5000 {
        if run.logistics().unwrap().production_stats().trees_planted == 1 {
            break;
        }
        run.step();
    }
    assert_eq!(run.logistics().unwrap().production_stats().trees_planted, 1);
    let mut resumed = resume_copy(&run);
    advance(&mut run, 5000);
    advance(&mut resumed, 5000);
    assert!(run.checkpoint() == resumed.checkpoint());
    assert_eq!(run.logistics().unwrap().production_stats().trees_planted, 3);
    for n in rear {
        assert_eq!(run.network().queries().object(n) & 0xfc38, 0xc430);
    }
}

#[test]
fn forester_grows_usable_timber_and_quarry_depletes_exactly() {
    let (mut w, r) = flat();
    set(&mut w, TARGET, 0xcc02);
    let mut run = single(&mut w, &r, supplied(Quarry), Quarry);
    advance(&mut run, 10000);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().quarried, 2);
    assert_eq!(run.network().queries().object(TARGET), 0);
    assert!(l.building_at(SITE).unwrap().exhausted);
    assert_eq!(l.mailbox().serial(), 1);
    assert_eq!(l.mailbox().letters[0].notice, mail::Notice::NoStone);
    conserved(l, &[(Stone, 12), (Board, 12)]);
    let (mut w, r) = flat();
    set(&mut w, TARGET, 0xc420);
    let mut run = single(&mut w, &r, supplied(Forester), Forester);
    let until = 33 - run.simulation().ticks() as usize;
    advance(&mut run, until);
    assert_eq!(run.network().queries().object(TARGET), 0xc420);
    advance(&mut run, 1);
    assert_eq!(run.network().queries().object(TARGET), 0xc430);
    advance(&mut run, 7000);
    let l = run.logistics().unwrap();
    assert!(l.production_stats().trees_planted > 1);
    assert!(super::super::fields::nearby(run.world(), SITE, 6)
        .any(|p| p != TARGET && run.network().queries().object(p) & 0xfc38 == 0xc430));
}

#[test]
fn hunter_claims_one_animal_and_leaves_the_duck() {
    let (mut w, mut r) = flat();
    // Two incident water triangles form a swimmable edge. A duck on
    // all-meadow terrain has no legal step and is removed by RunAnimal.
    r.grounds[1] = Ground::Water;
    let ne = w.neighbour(TARGET, NorthEast);
    let at = |n: Node| (n.x + 32 * n.y) as usize;
    w.plane_mut(Layer::Lower)[at(ne)] = 1;
    w.plane_mut(Layer::Right)[at(TARGET)] = 1;
    w.animals.extend([(TARGET, 1), (TARGET, 6)]);
    let mut run = single(&mut w, &r, supplied(Hunter), Hunter);
    advance(&mut run, 8500);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().hunted, 1);
    assert_eq!(l.depot.stock.wares[Ham as usize], 1);
    let survivors: Vec<_> = l.wildlife().collect();
    assert_eq!(survivors.len(), 1);
    let (id, duck) = survivors[0];
    assert_eq!((id, duck.kind), (1, 6));
    assert!([TARGET, TARGET.adjacent(East)].contains(&duck.node));
    assert_eq!(l.animal(duck.node), Some(6));
    assert!(l.works.claims.is_empty());
    assert!(l.works.carcasses.is_empty());
    conserved(l, &[(Ham, 0)]);
}

#[test]
fn donkey_walks_from_the_breeder_to_storage() {
    let (mut w, r) = flat();
    let mut s = supplied(DonkeyBreeder);
    s.inventory.wares[Grain as usize] = 1;
    s.inventory.wares[Water as usize] = 1;
    let mut run = single(&mut w, &r, s, DonkeyBreeder);
    let mut on_road = false;
    for _ in 0..10000 {
        run.step();
        let l = run.logistics().unwrap();
        let walking = l
            .workers()
            .any(|w| w.job == Job::Donkey && w.motion.is_some());
        if walking {
            assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 0);
        }
        on_road |= walking;
    }
    let l = run.logistics().unwrap();
    assert!(on_road);
    assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 1);
    assert_eq!(l.production_stats().donkeys, 1);
    conserved(l, &[(Water, 1), (Grain, 1)]);
}

#[test]
fn new_stores_retain_the_builder_and_use_a_local_gate() {
    for k in [Storehouse, Harbor] {
        let (mut w, r) = flat();
        w.plane_mut(Layer::Lower)[(SITE.x + SITE.y * 32) as usize] |= 0x40;
        let mut s = supplied(k);
        s.inventory.workers[Job::Builder as usize] = 1;
        let mut run = single(&mut w, &r, s, k);
        advance(&mut run, 9500);
        let l = run.logistics().unwrap();
        let d = l.depot_at(SITE).unwrap();
        assert_eq!(d.stock.workers[Job::Builder as usize], 1);
        assert_eq!(l.depot.stock.workers[Job::Builder as usize], 0);
        assert!(d.stock.helpers() > 0);
        assert_eq!(l.depots().count(), 2);
        conserved(l, &[(Board, 12), (Stone, 12)]);
    }
}

#[test]
fn secondary_store_receives_quarry_stone_then_supplies_another_site_after_a_cut() {
    let (mut w, r) = flat();
    set(&mut w, TARGET, 0xcc03);
    let mut s = supplied(Quarry);
    let store = Node { x: 19, y: 16 };
    let entrance = store.adjacent(SouthEast);
    // The local builder must be reused. No replacement hammer in HQ.
    s.inventory.workers[Job::Builder as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let local = link(&mut run, GATE, 3);
    build(&mut run, store, Storehouse);
    advance(&mut run, 6000);
    run = resume_copy(&run);
    link(&mut run, entrance, 3);
    build(&mut run, SITE, Quarry);
    advance(&mut run, 10000);
    let l = run.logistics().unwrap();
    let d = l.depot_at(store).unwrap();
    assert_eq!(d.stock.wares[Stone as usize], 3);
    assert_eq!(l.depot.stock.wares[Stone as usize], 9);
    assert_eq!(d.stock.workers[Job::Builder as usize], 1);
    let road = run.network().flag(local).unwrap().exits[West as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    edit(&mut run, Edit::Begin(local, Kind::Land));
    for _ in 0..3 {
        edit(&mut run, Edit::Step(SouthWest));
    }
    let end = entrance
        .adjacent(SouthWest)
        .adjacent(SouthWest)
        .adjacent(SouthWest);
    edit(&mut run, Edit::Finish);
    let f = build(&mut run, end.adjacent(NorthWest), Mill);
    let mut cargo = false;
    for _ in 0..3000 {
        run.step();
        let l = run.logistics().unwrap();
        for (_, w) in l.wares().filter(|(_, w)| w.target == f) {
            assert_eq!(w.source, local);
            assert_eq!(w.material, Stone);
            cargo |= matches!(w.location, Location::Carried(_));
        }
    }
    let l = run.logistics().unwrap();
    assert!(cargo);
    assert_eq!(l.depot_at(store).unwrap().stock.wares[Stone as usize], 1);
    assert_eq!(l.building(f).unwrap().stock[Stone as usize], 2);
    assert_eq!(l.building(f).unwrap().stage, Stage::Construction);
    conserved(l, &[(Stone, 12), (Board, 12)]);
    let mut twin = resume_copy(&run);
    link(&mut twin, GATE, 3);
    link(&mut run, GATE, 3);
    for _ in 0..5000 {
        assert_eq!(run.step(), twin.step());
    }
    assert_eq!(run.checkpoint(), twin.checkpoint());
    let l = run.logistics().unwrap();
    assert_eq!(l.building(f).unwrap().stage, Stage::Ready);
    conserved(l, &[(Board, 12), (Stone, 12)]);
}

#[test]
fn late_hunter_depends_on_actual_forest_and_is_replayable() {
    let (mut w, r) = flat();
    let (mut twin, _) = flat();
    for world in [&mut w, &mut twin] {
        // Unhuntable waterfowl don't occupy any of the four game slots.
        world.animals.extend([(Node { x: 10, y: 1 }, 6); 4]);
        for x in 0..9 {
            for y in 0..8 {
                set(world, Node { x, y }, 0xc430);
            }
        }
    }
    let mut a = single(&mut w, &r, supplied(Hunter), Hunter);
    let mut b = single(&mut twin, &r, supplied(Hunter), Hunter);
    for _ in 0..10000 {
        a.step();
        b.step();
        if b.simulation().ticks().is_multiple_of(89) {
            b = resume_copy(&b);
        }
    }
    assert!(a.checkpoint() == b.checkpoint());
    assert!(a.logistics().unwrap().production_stats().hunted > 0);
    conserved(a.logistics().unwrap(), &[(Ham, 0)]);
}

#[test]
fn linked_brewery_and_armory_train_two_privates_from_real_deliveries() {
    let (mut w, r) = flat();
    let mut s = supplied(Brewery);
    s.inventory.workers[Job::Armorer as usize] = 1;
    let initial = [
        (Board, 12),
        (Stone, 12),
        (Coal, 4),
        (Iron, 4),
        (Water, 2),
        (Grain, 2),
        (Beer, 0),
        (Sword, 0),
        (Shield, 0),
    ];
    for (m, count) in initial {
        s.inventory.wares[m as usize] = count as u16;
    }
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let near = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    link(&mut run, near.adjacent(SouthEast), 3);
    build(&mut run, near, Brewery);
    build(&mut run, SITE, Armory);
    for _ in 0..150 {
        advance(&mut run, 100);
        conserved(run.logistics().unwrap(), &initial);
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.counts.trained, 2);
    assert_eq!(l.depot.stock.workers[Job::Private as usize], 2);
    for m in [Beer, Sword, Shield] {
        assert_eq!(l.production_stats().produced[m as usize], 2);
        assert_eq!(l.production_stats().used[m as usize], 2);
    }
}

#[test]
fn busy_store_entrance_is_distinct_from_a_missing_worker_and_a_cut_road() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.workers[Job::Builder as usize] = 1;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 8000);
    // Keep a fixed snapshot of the two inventories while changing only
    // door occupancy and connectivity. The only builder lives in the store.
    let mut l = run.logistics().unwrap().clone();
    let gate = l.depot.flag;
    let store = l.depot_at(SITE).unwrap().flag;
    let builder = |l: &Logistics, net: &Network| l.hiring(net, gate, Job::Builder);
    assert_eq!(builder(&l, run.network()), Ok(store));
    assert_eq!(
        l.hiring(run.network(), gate, Job::Private),
        Err(HireError::Unavailable)
    );
    l.store_mut(store).gate = Some(WorkerId(123));
    assert_eq!(builder(&l, run.network()), Err(HireError::DoorBusy));
    // FindFigure chooses the stocked store before SendFigure tests HOME.
    assert_eq!(
        l.hiring(run.network(), store, Job::Helper),
        Err(HireError::DoorBusy)
    );
    l.store_mut(store).stock.workers[HELPER] = 0;
    assert_eq!(l.hiring(run.network(), store, Job::Helper), Ok(gate));
    let road = run.network().flag(gate).unwrap().exits[East as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    assert_eq!(builder(&l, run.network()), Err(HireError::NoPath));
}

mod recovery;
mod stranded;

mod occupation;
mod training;

#[test]
fn mixed_shore_entrance_is_normal_but_a_placed_landing_still_blocks_buildings() {
    let gate = SITE.adjacent(SouthEast);
    for kind in [Harbor, Farm, Woodcutter] {
        for landing in [true, false] {
            let (mut w, mut r) = flat();
            r.grounds[1] = Ground::Water;
            w.plane_mut(Layer::Lower)[16 * 32 + 22] |= 0x40;
            for layer in [Layer::Lower, Layer::Right] {
                w.plane_mut(layer)[17 * 32 + 22] = 1;
            }
            let mut run = start(&mut w, &r, 12, 12);
            assert!(run.network().queries().terrain(gate).any_swim());
            if landing {
                edit(&mut run, Edit::Place(gate));
                let f = run.network().flag_at(gate).unwrap();
                assert!(run.network().flag(f).unwrap().flag.landing);
                assert!(matches!(
                    send(
                        &mut run,
                        Command::Found {
                            player: 0,
                            at: SITE,
                            kind
                        }
                    ),
                    Outcome::Found(Err(_))
                ));
            } else {
                let f = build(&mut run, SITE, kind);
                assert!(!run.network().flag(f).unwrap().flag.landing);
            }
        }
    }
}
