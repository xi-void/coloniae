use super::*;
use Policy::{Export, Stop};
use StockItem::{Ware as Goods, Worker as Person};

mod redistribution;
mod transport;

fn order(run: &mut Replay, cmd: Manage) {
    assert_eq!(
        send(run, Command::Manage(cmd)),
        Outcome::Campaign(Ok(())),
        "{cmd:?}"
    );
}

#[test]
fn recruitment_is_local_uses_free_kits_and_pre_arrival_helpers() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 5000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.depot_at(SITE).unwrap().flag;
    for m in [Beer, Sword, Shield] {
        let home = if m == Beer { l.depot.flag } else { f };
        l.store_mut(home).stock.wares[m as usize] = 4;
    }
    l.replenish_stores();
    assert_eq!(l.counts.trained, 0, "split between depots");
    assert_eq!(l.store(f).storage_score(Beer), 25);
    assert_eq!(l.store(f).storage_score(Sword), 5);
    assert_eq!(l.store(f).storage_score(Shield), 5);
    assert_eq!(l.depot.storage_score(Shield), 15);
    l.store_mut(f).stock.wares[Beer as usize] = 4;
    l.store_mut(f).stock.workers[HELPER] = 0;
    l.replenish_stores();
    assert_eq!(l.counts.trained, 0, "arrivals become available next pulse");
    assert_eq!(l.store(f).stock.helpers(), 1);

    l.store_mut(f).stock.workers[HELPER] = 8;
    let id = l.reserve(Sword, l.depot.flag, true, l.tick);
    l.wares.get_mut(&id).unwrap().source = f;
    for _ in 0..5 {
        assert!(l.manage(0, Manage::Military(0, false)));
    }
    l.replenish_stores();
    assert_eq!(l.counts.trained, 1, "50 percent of three unreserved sets");
    assert!(l.manage(0, Manage::ResetMilitary));
    l.replenish_stores();
    assert_eq!(l.counts.trained, 3);
    assert_eq!(l.store(f).stock.workers[Job::Private as usize], 3);
    for m in [Beer, Sword, Shield] {
        assert_eq!(l.store(f).stock.wares[m as usize], 1);
        assert_eq!(l.production_stats().used[m as usize], 3);
    }
    assert_eq!(l.stock_left(l.store(f), Sword), 0);
    assert_eq!(l.wares[&id].location, Location::Reserved);
}

#[test]
fn transfer_between_depots_requires_routes_admission_and_real_travel() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.wares[Beer as usize] = 1;
    s.inventory.workers[Job::Baker as usize] = 1;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
    for item in [Person(Job::Baker), Goods(Beer)] {
        order(&mut run, Manage::Storage(to, item, Stop));
        order(&mut run, Manage::Storage(from, item, Export));
    }
    advance(&mut run, 300);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.wares[Beer as usize], 1);
    assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
    let road = run.network().flag(from).unwrap().exits[East as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    for item in [Person(Job::Baker), Goods(Beer)] {
        order(&mut run, Manage::Storage(to, item, Stop));
    }
    advance(&mut run, 300);
    let l = run.logistics().unwrap();
    assert_eq!(l.store(to).stock.wares[Beer as usize], 0);
    assert_eq!(l.store(to).stock.workers[Job::Baker as usize], 0);
    assert_eq!(l.depot.stock.wares[Beer as usize], 1);
    assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);

    assert_eq!(link(&mut run, GATE, 6), to);
    let mut saw_worker = false;
    let mut saw_cargo = false;
    for _ in 0..1600 {
        run.step();
        let l = run.logistics().unwrap();
        conserved(l, &[(Beer, 1)]);
        let walking = l.workers().filter(|w| w.job == Job::Baker).count();
        let inside = l
            .depots()
            .map(|d| usize::from(d.stock.workers[Job::Baker as usize]))
            .sum::<usize>();
        assert_eq!(walking + inside, 1);
        saw_cargo |= l
            .wares()
            .any(|(_, v)| v.material == Beer && matches!(v.location, Location::Carried(_)));
        if walking != 0 && !saw_worker {
            saw_worker = true;
            let mut other = resume_copy(&run);
            for _ in 0..60 {
                assert_eq!(run.step(), other.step());
            }
            assert_eq!(run.checkpoint(), other.checkpoint());
        }
    }
    assert!(saw_worker && saw_cargo);
    let l = run.logistics().unwrap();
    assert_eq!(l.store(to).stock.wares[Beer as usize], 1);
    assert_eq!(l.store(to).stock.workers[Job::Baker as usize], 1);
    assert_eq!(l.depot.stock.wares[Beer as usize], 0);
    assert_eq!(l.depot.stock.workers[Job::Baker as usize], 0);
}

#[test]
fn stop_mid_batch_finishes_paid_work_then_pauses_new_orders() {
    let (mut w, r) = flat();
    let mut s = supplied(Brewery);
    for m in [Grain, Water] {
        s.inventory.wares[m as usize] = 4;
    }
    let mut run = single(&mut w, &r, s, Brewery);
    let gate = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    let active = |run: &Replay| {
        run.logistics()
            .unwrap()
            .building(gate)
            .unwrap()
            .started
            .is_some()
    };
    for _ in 0..9000 {
        if active(&run) {
            break;
        }
        run.step();
    }
    assert!(active(&run));
    order(&mut run, Manage::Production(gate, false));
    let mut run = resume_copy(&run);
    advance(&mut run, 4000);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().stored[Beer as usize], 1);
    assert!(!l.management().producing(gate));
    for m in [Grain, Water] {
        assert_eq!(l.production_stats().used[m as usize], 1);
    }
    order(&mut run, Manage::Production(gate, true));
    advance(&mut run, 10000);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().stored[Beer as usize], 4);
    conserved(l, &[(Grain, 4), (Water, 4), (Beer, 0)]);
}

#[test]
fn military_steps_reserves_and_page_policies_survive_native_saves() {
    let (mut w, r) = flat();
    let mut s = fixture(8, 0);
    s.inventory.workers[Job::Private as usize] = 2;
    s.inventory.workers[Job::General as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 45).unwrap();
    let gate = run.logistics().unwrap().depot.flag;
    assert_eq!(run.logistics().unwrap().management().reserve(0), (0, 0));
    run.initialize_reserve();
    advance(&mut run, 60);
    assert_eq!(run.logistics().unwrap().management().reserve(0), (1, 1));
    order(&mut run, Manage::Reserve(0, true));
    order(&mut run, Manage::Military(1, false));
    order(&mut run, Manage::StoragePage(gate, true, Stop));
    order(&mut run, Manage::Storage(gate, Person(Job::Helper), Stop));
    order(&mut run, Manage::StoragePage(gate, false, Export));
    order(&mut run, Manage::Transport(12, 0));
    let mut run = resume_copy(&run);
    let l = run.logistics().unwrap();
    assert_eq!(l.transport_order()[0], 12);
    assert_eq!(l.transport_rank(Shield), 0);
    assert_eq!(l.transport_rank(Sword), 0);
    assert!(l.transport_rank(Log) > 0);
    assert_eq!(l.management().military(1), 25);
    for m in Material::ALL {
        assert!(l.management().policy(gate, Goods(m), Export));
    }
    for j in Job::ALL {
        assert_eq!(
            l.management().policy(gate, Person(j), Stop),
            j != Job::Helper
        );
    }
    assert_eq!(l.management().reserve(0), (2, 2));
    assert_eq!(l.management().reserve(4), (1, 1));
    assert_eq!(l.depot.stock.workers[Job::Private as usize], 0);
    assert_eq!(l.hq_defender(), Some(0));
    order(&mut run, Manage::Reserve(4, false));
    order(&mut run, Manage::ResetMilitary);
    order(&mut run, Manage::ResetTransport);
    let mut l = run.logistics().unwrap().clone();
    assert_eq!(l.management().reserve(4), (0, 0));
    assert_eq!(l.hq_defender(), Some(4));
    l.hq_casualty(4);
    assert_eq!(l.hq_defender(), Some(0));
    l.hq_casualty(0);
    assert_eq!(l.management().reserve(0), (1, 2));
    assert_eq!(l.transport_order(), (0..14).collect::<Vec<_>>());
    assert_eq!(l.management().military(1), 50);
}

#[test]
fn one_coin_trains_one_per_rank_and_reopens_demand_on_new_arrivals() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Fortress), Fortress);
    advance(&mut run, 9000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.building_at(SITE).unwrap().flag;
    assert_eq!(l.occupation(f, 0), 1);
    assert_eq!(l.occupation(f, 1), 2);
    assert_eq!(l.occupation(f, 2), 9);
    assert!(l.manage(0, Manage::Military(5, true)));
    assert_eq!(l.occupation(f, 1), 3);
    let mut extra = BTreeMap::from([(SITE, vec![0, 1, 1, 2, 3])]);
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.stock[Coin as usize] = 1;
    b.training = 21;
    assert!(l.manage(0, Manage::Coins(f, false)));
    l.promote_garrisons(&mut extra, |_| None);
    assert_eq!(
        l.resident(l.building(f).unwrap()),
        Some(Job::PrivateFirstClass)
    );
    assert_eq!(extra[&SITE], vec![0, 2, 1, 3, 4]);
    assert_eq!(l.production_stats().used[Coin as usize], 1);
    assert_eq!(l.production_stats().promotions, 4);
    l.depot.stock.wares[Coin as usize] = 1;
    l.request_nonindustrial(run.network());
    assert!(l.requests.is_empty());
    assert!(l.manage(0, Manage::Coins(f, true)));
    l.request_nonindustrial(run.network());
    assert_eq!(l.requests.len(), 1);
    l.works.check_demand();
}

#[test]
fn invalid_controls_leave_state_unchanged() {
    let (mut w, r) = flat();
    let run = single(&mut w, &r, supplied(Brewery), Brewery);
    let mut l = run.logistics().unwrap().clone();
    let site = l.building_at(SITE).unwrap().flag;
    let old = l.clone();
    for invalid in [
        Manage::Reserve(5, true),
        Manage::Military(7, false),
        Manage::Transport(14, 0),
        Manage::Transport(0, 14),
        Manage::Coins(site, true),
        Manage::StoragePage(site, false, Stop),
        Manage::Production(site, false),
        Manage::Production(l.depot.flag, false),
    ] {
        assert!(!l.manage(0, invalid));
    }
    assert!(!l.manage(1, Manage::Reserve(2, true)));
    assert_eq!(l, old);
}

#[test]
#[ignore = "reads the German Gold executable from S2_DATA"]
fn german_gold_settings_and_carry_groups_match_the_installed_tables() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("S2_DATA"));
    let exe = crate::assets::records(&root).unwrap();
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 8, 2);
    run.initialize_reserve();
    let management = run.logistics().unwrap().management();
    for i in 0..7 {
        assert_eq!(management.military(i), exe[0x1cb140 + i as usize]);
    }
    for i in 0..5 {
        let pos = 0x1cb16c + 4 * i as usize;
        assert_eq!(
            u32::from(management.reserve(i).1),
            u32::from_le_bytes(exe[pos..pos + 4].try_into().unwrap())
        );
    }
    for m in Material::ALL {
        assert_eq!(m.group(), exe[0x1cb4b8 + 5 * m as usize + 4]);
    }
}

#[test]
fn single_recruit_waits_for_the_next_pulse_and_reserve_at_the_gate() {
    let (mut w, r) = flat();
    let mut s = fixture(4, 0);
    for m in [Beer, Sword, Shield] {
        s.inventory.wares[m as usize] = 1;
    }
    let mut run = Replay::with_hq(&mut w, &r, START, s, 45).unwrap();
    run.initialize_reserve();
    order(&mut run, Manage::Military(0, false));
    advance(&mut run, 237);
    assert_eq!(run.simulation().frame(), 239);
    assert_eq!(run.logistics().unwrap().counts.trained, 0);
    order(&mut run, Manage::Military(0, true));
    advance(&mut run, 238);
    assert_eq!(run.logistics().unwrap().counts.trained, 0);
    let mut restored = resume_copy(&run);
    for _ in 0..49 {
        assert_eq!(run.step(), restored.step());
        assert_eq!(run.checkpoint(), restored.checkpoint());
        let l = run.logistics().unwrap();
        assert_eq!(l.counts.trained, 1);
        assert_eq!(
            l.depot.stock.workers[Job::Private as usize] + u16::from(l.management().reserve(0).0),
            1
        );
        conserved(l, &[(Beer, 1), (Sword, 1), (Shield, 1)]);
    }
    assert_eq!(run.logistics().unwrap().management().reserve(0), (1, 1));
}

#[test]
fn dispatch_respects_transport_order_and_tools_held_for_the_porter() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.wares[Hammer as usize] = 1;
    s.inventory.wares[Beer as usize] = 1;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 7000);
    let l = run.logistics().unwrap();
    let from = l.depot.flag;
    let to = l.depot_at(SITE).unwrap().flag;
    for m in [Beer, Hammer] {
        order(&mut run, Manage::Storage(from, Goods(m), Export));
    }
    let mut l = run.logistics().unwrap().clone();
    assert!(l.manage(0, Manage::Transport(11, 0)));
    l.process_transfers(run.network(), true);
    let first = l.wares[&l.requests[0]].clone();
    assert_eq!(
        (first.source, first.target, first.material),
        (from, to, Hammer)
    );
    assert_eq!(l.stock_left(&l.depot, Hammer), 0);
    assert_eq!(
        l.hiring(run.network(), to, Job::Geologist),
        Err(HireError::Unavailable)
    );
    assert_eq!(l.stock_left(&l.depot, Beer), 1);
}

#[test]
fn recruiting_kit_shortage_changes_the_real_freight_destination() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    let hq = run.logistics().unwrap().depot.flag;
    let store = run.logistics().unwrap().depot_at(SITE).unwrap().flag;
    let middle = Node {
        x: GATE.x + 3,
        y: GATE.y,
    };
    let Change::Placed(source) = edit(&mut run, Edit::Place(middle)) else {
        panic!()
    };
    let mut l = run.logistics().unwrap().clone();
    l.store_mut(store).stock.wares[Sword as usize] = 4;
    l.store_mut(store).stock.wares[Shield as usize] = 4;
    assert_eq!(l.destination(run.network(), source, Beer), Some(store));
    assert!(l.manage(0, Manage::Storage(store, Goods(Beer), Stop)));
    assert_eq!(l.destination(run.network(), source, Beer), Some(hq));
    assert!(l.manage(0, Manage::Storage(hq, Goods(Beer), Export)));
    assert_eq!(l.destination(run.network(), source, Beer), None);
}

fn fill_entrance(l: &mut Logistics, net: &Network, f: FlagId) {
    // Completed test deliveries permanently occupy the eight slots.
    for _ in 0..8 {
        let id = l.reserve(Board, f, false, l.tick);
        assert_eq!(l.requests.pop_back(), Some(id));
        assert!(l.put(net, f, id));
    }
    assert!(l.full(f));
}

#[test]
fn full_flags_and_outstanding_wares_do_not_freeze_personnel_exports() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    let net = run.network();
    let mut l = run.logistics().unwrap().clone();
    let from = l.depot.flag;
    let to = l.depot_at(SITE).unwrap().flag;
    for f in [from, to] {
        fill_entrance(&mut l, net, f);
    }
    l.depot.stock.workers[Job::Baker as usize] = 1;
    l.depot.stock.wares[Beer as usize] = 2;
    let held = l.reserve(Beer, to, true, l.tick);
    for item in [Person(Job::Baker), Goods(Beer)] {
        assert!(l.manage(0, Manage::Storage(from, item, Export)));
    }
    for _ in 0..2 {
        l.process_transfers(net, true);
    }
    let id = l.depot.gate.unwrap();
    assert_eq!(l.workers[&id].duty, Duty::Transfer(to));
    assert_eq!(l.depot.stock.workers[Job::Baker as usize], 0);
    assert_eq!(l.wares[&held].location, Location::Reserved);
    let mut roads = Network::from_queries(net.queries());
    let mut rng = crate::sim::GameplayRng::new(0);
    for _ in 0..500 {
        let tick = l.tick + 1;
        l.advance(&mut roads, tick, tick as u16, &mut rng);
        if let Some(worker) = l.workers.get(&id) {
            assert_eq!(worker.job, Job::Baker);
        } else {
            break;
        }
    }
    assert!(!l.workers.contains_key(&id));
    assert_eq!(l.store(to).stock.workers[Job::Baker as usize], 1);
    assert_eq!(l.depot.stock.wares[Beer as usize], 2);
    assert_eq!(l.requests.len(), 1);
    assert!(l.full(from) && l.full(to));
    l.validate(net, l.tick).unwrap();
}

#[test]
fn reinforcement_walks_from_full_hq_to_full_fortress() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Fortress), Fortress);
    advance(&mut run, 9000);
    let mut l = run.logistics().unwrap().clone();
    let from = l.depot.flag;
    let to = l.building_at(SITE).unwrap().flag;
    for f in [from, to] {
        fill_entrance(&mut l, run.network(), f);
    }
    assert_eq!(l.local_ranks(SITE), &[]);
    l.depot.stock.workers[Job::Private as usize] = 1;
    for _ in 0..4 {
        assert!(l.manage(0, Manage::Military(4, true)));
    }
    assert!(l.occupation(to, 0) > 1);
    let mut net = Network::from_queries(run.network().queries());
    let road = net
        .route(from, to, Mode::Walk)
        .unwrap()
        .route
        .unwrap()
        .roads[0];
    let age = net.road_age(road).unwrap();
    l.advance_posts(&mut net, 28);
    assert_eq!(l.depot.stock.workers[Job::Private as usize], 0);
    assert!(l.local_ranks(SITE).is_empty());
    for frame in 29..400 {
        l.advance_posts(&mut net, frame);
    }
    assert_eq!(net.road_age(road), Some(age + 1));
    assert_eq!(l.local_ranks(SITE), &[0]);
    assert!(l.full(from) && l.full(to));
    l.validate(run.network(), l.tick).unwrap();
}

#[test]
fn separate_depots_staff_distinct_roads_on_the_same_pulse() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    let mut l = run.logistics().unwrap().clone();
    let mut net = Network::from_queries(run.network().queries());
    let h = l.depot.flag;
    let store = l.depot_at(SITE).unwrap().flag;
    fill_entrance(&mut l, &net, h);
    let prior = l.counts.recruited;
    let mut recruits = Vec::new();
    for (from, dir) in [(h, SouthWest), (store, SouthWest)] {
        assert!(l.store(from).stock.helpers() > 0);
        for edit in [
            Edit::Begin(from, Kind::Land),
            Edit::Step(dir),
            Edit::Step(dir),
            Edit::Finish,
        ] {
            l.edit(&mut net, 0, edit).unwrap();
        }
        let road = net.flag(from).unwrap().exits[dir as usize].unwrap();
        recruits.push((from, road, l.store(from).stock.helpers()));
    }
    l.orders(&net);
    assert_eq!(l.counts.recruited, prior + 2);
    assert_eq!(l.unstaffed(), 0);
    for (from, road, before) in recruits {
        let id = l.staff[&road].unwrap();
        assert_eq!(l.store(from).gate, Some(id));
        assert_eq!(l.workers[&id].duty, Duty::Recruit(road));
        assert_eq!(l.store(from).stock.helpers(), before - 1);
    }
    assert!(l.full(h));
    assert!(!l.full(store));
    l.validate(&net, l.tick).unwrap();
}

#[test]
fn sustained_exports_promote_the_road_and_one_real_pack_animal_assists() {
    let (mut w, r) = flat();
    let mut stock = supplied(Storehouse);
    stock.inventory.workers[Job::Donkey as usize] = 1;
    stock.inventory.wares[Beer as usize] = 236;
    let mut run = single(&mut w, &r, stock, Storehouse);
    advance(&mut run, 5000);
    let h = run.logistics().unwrap().depot.flag;
    let road = run.network().flag(h).unwrap().exits[East as usize].unwrap();
    let human = run.logistics().unwrap().staff[&road].unwrap();
    order(&mut run, Manage::Storage(h, Goods(Beer), Export));
    let mut upgraded = None;
    let mut hired = None;
    let mut first_load = None;
    let mut both = false;
    let mut restored: Option<Replay> = None;
    for _ in 0..75000 {
        let changes = run.step();
        if let Some(twin) = &mut restored {
            assert_eq!(changes, twin.step());
        }
        let tick = run.simulation().ticks();
        let l = run.logistics().unwrap();
        if tick.is_multiple_of(250) {
            conserved(l, &[(Beer, 236)]);
        }
        assert_eq!(l.staff[&road], Some(human));
        if !run.network().upgraded(road) {
            assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 1);
            assert!(l.donkeys.is_empty());
            continue;
        }
        if upgraded.is_none() {
            upgraded = Some(tick);
            assert_eq!(run.network().road_byte(GATE) & 3, 2);
            assert_eq!(run.network().road_age(road), Some(100));
            assert!(run.network().state.improved_flag(GATE));
            restored = Some(resume_copy(&run));
        }
        let Some(id) = l.road_donkey(road) else {
            continue;
        };
        assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 0);
        let pack = &l.workers[&id];
        assert_eq!(pack.job, Job::Donkey);
        assert_ne!(human, id);
        assert_eq!(l.workers().filter(|w| w.job == Job::Donkey).count(), 1);
        if hired.is_none() {
            assert_eq!(pack.duty, Duty::Recruit(road));
            assert_eq!(pack.motion.unwrap().from, START);
            hired = Some(id);
            assert!(run.checkpoint() == restored.as_ref().unwrap().checkpoint());
            restored = Some(resume_copy(&run));
        }
        assert_eq!(hired, Some(id));
        if pack.cargo.is_some() && pack.motion.is_some() {
            assert_eq!(pack.duty, Duty::Serve(road));
            both |= l.workers[&human].cargo.is_some();
            if first_load.is_none() {
                first_load = Some(tick);
                assert!(run.checkpoint() == restored.as_ref().unwrap().checkpoint());
                restored = Some(resume_copy(&run));
                let mut split = resume_copy(&run);
                let junction = Node {
                    x: GATE.x + 3,
                    y: GATE.y,
                };
                let Change::Placed(mid) = edit(&mut split, Edit::Place(junction)) else {
                    panic!()
                };
                for half in split
                    .network()
                    .flag(mid)
                    .unwrap()
                    .exits
                    .into_iter()
                    .flatten()
                {
                    assert!(split.network().upgraded(half));
                }
                split = resume_copy(&split);
                advance(&mut split, 2000);
                let after = split.logistics().unwrap();
                assert_eq!(after.donkeys.len(), 1);
                assert_eq!(after.staff.values().flatten().count(), 2);
                conserved(after, &[(Beer, 236)]);
                resume_copy(&split);
                let mut cut = resume_copy(&run);
                edit(&mut cut, Edit::RemoveRoad(road));
                cut = resume_copy(&cut);
                advance(&mut cut, 1800);
                let after = cut.logistics().unwrap();
                assert!(after.donkeys.is_empty());
                assert_eq!(
                    after
                        .depots()
                        .map(|d| d.stock.workers[Job::Donkey as usize])
                        .sum::<u16>(),
                    1
                );
                conserved(after, &[(Beer, 236)]);
                resume_copy(&cut);
            }
        }
        if l.depot_at(SITE).unwrap().stock.wares[Beer as usize] == 236 {
            break;
        }
    }
    eprintln!(
        "promotion {upgraded:?}, first moving donkey load {first_load:?}, complete tick {}",
        run.simulation().ticks()
    );
    assert!(both && first_load.is_some());
    assert!(run.checkpoint() == restored.unwrap().checkpoint());
    let l = run.logistics().unwrap();
    assert_eq!(l.depot_at(SITE).unwrap().stock.wares[Beer as usize], 236);
    conserved(l, &[(Beer, 236)]);
    resume_copy(&run);
}

// Compare equal-length corridors under the live export, staffing and
// upgrade rules. Only the junction layout and supplied load/animals vary.
#[test]
#[ignore = "requires German Gold game files"]
fn ai_flag_spacing() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    println!("spacing,steps,donkeys,load,first,last,carriers,pack_peak,handoffs,blocked");
    for (donkeys, load) in [(0, 1), (0, 236), (1, 236), (3, 236)] {
        for layout in [
            "5", "23", "32", "6", "24", "42", "33", "222", "7", "34", "43", "223", "232", "322",
        ] {
            let (mut world, rules) = flat();
            let mut s = start.clone();
            s.inventory = supplied(Storehouse).inventory;
            s.inventory.workers[Job::Donkey as usize] = donkeys;
            s.inventory.wares[Beer as usize] = load;
            let mut run = Replay::with_hq(&mut world, &rules, START, s, 1234).unwrap();
            let mut gate = GATE;
            for digit in layout.bytes() {
                let steps = digit - b'0';
                link(&mut run, gate, steps);
                gate.x += i32::from(steps);
            }
            let at = gate.adjacent(NorthWest);
            build(&mut run, at, Storehouse);
            while run.simulation().ticks() < 6000 {
                run.step();
            }
            let l = run.logistics().unwrap();
            let home = l.depot.flag;
            let before = l.counts();
            assert!(l.depot_at(at).is_some());
            assert_eq!(l.unstaffed(), 0);
            let mut first = None;
            let mut peak = 0;
            order(&mut run, Manage::Storage(home, Goods(Beer), Export));
            loop {
                run.step();
                let l = run.logistics().unwrap();
                let t = l.tick - 6000;
                let n = l.depot_at(at).unwrap().stock.wares[Beer as usize];
                peak = peak.max(l.donkeys.len());
                if n > 0 {
                    first.get_or_insert(t);
                }
                if n == load {
                    conserved(l, &[(Beer, load.into())]);
                    let counts = l.counts();
                    println!(
                        "{layout},{},{donkeys},{load},{},{t},{},{peak},{},{}",
                        gate.x - GATE.x,
                        first.unwrap(),
                        l.staff.len(),
                        counts.handoffs - before.handoffs,
                        counts.blocked - before.blocked
                    );
                    break;
                }
                assert!(t < 100000, "{layout} remaining {}", load - n);
            }
        }
    }
}
