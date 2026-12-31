//! Mirror the same supplied district into the home pilot and rival seats.
//! Neither side starts with a soldier, ore, metal, kit or coin.
use super::*;
use crate::{assets::mission::Start, world::Ground};
use BuildingKind::*;
use Material::*;

const POST: Node = Node { x: 36, y: 24 };
fn district(side: usize, sustained: bool) -> (World, WorldRules, Mission) {
    let mut w = World::new(72, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Mountain1;
    w.plane_mut(Layer::Resources).fill(0x27);
    let at = |n: Node| (72 * n.y + n.x) as usize;
    let mut sites = vec![(POST, Guardhouse)];
    for (p, kind, tag) in [
        (Node { x: 24, y: 24 }, CoalMine, 0x47),
        (Node { x: 29, y: 18 }, IronMine, 0x4f),
        (Node { x: 31, y: 30 }, GoldMine, 0x57),
        (Node { x: 25, y: 30 }, CoalMine, 0x47),
        (Node { x: 35, y: 18 }, CoalMine, 0x47),
    ]
    .into_iter()
    .take(if sustained { 5 } else { 3 })
    {
        use Direction::*;
        for (layer, n) in [
            (Layer::Lower, p.adjacent(NorthEast)),
            (Layer::Right, p),
            (Layer::Lower, p),
            (Layer::Right, p.adjacent(West)),
            (Layer::Lower, p.adjacent(NorthWest)),
            (Layer::Right, p.adjacent(NorthWest)),
        ] {
            w.plane_mut(layer)[at(n)] = 1;
        }
        for n in fields::nearby(&w, p, 2).chain([p]).collect::<Vec<_>>() {
            w.plane_mut(Layer::Resources)[at(n)] = tag;
        }
        sites.push((p, kind));
    }
    if sustained {
        // Distinct ridges. Only the original five mines are scripted.
        // Keep the inner meadow. Widen the outer ridges by one ring
        // so their replacement mines have aligned entrances as well.
        for center in fields::nearby(&w, Node { x: 30, y: 24 }, 10)
            .chain(fields::nearby(&w, POST, 9))
            .collect::<Vec<_>>()
        {
            let at_home = territory::distance(&w, Node { x: 30, y: 24 }, center);
            if at_home < 6 || territory::distance(&w, POST, center) < 4 || center.x >= 42 {
                continue;
            }
            let tag = match center.y {
                ..=18 => 0x4f,
                29.. => 0x57,
                _ => 0x47,
            };
            for layer in [Layer::Lower, Layer::Right] {
                w.plane_mut(layer)[at(center)] = 1;
            }
            // The grid shifts the SW and NE coal sites onto the gold
            // and iron rows. Keep the scripted two-ring deposits intact.
            let cell = &mut w.plane_mut(Layer::Resources)[at(center)];
            if *cell == 0x27 {
                *cell = tag;
            }
        }
    }
    let mut stock = Inventory::default();
    for (m, n) in [
        (Board, 100),
        (Stone, 100),
        (Bread, 2000),
        (Water, 300),
        (Grain, 200),
    ] {
        stock.wares[m as usize] = n;
    }
    for (j, n) in [
        (Job::Helper, 70),
        (Job::Builder, 5),
        (Job::Miner, 30),
        (Job::Geologist, 1),
        (Job::Minter, 1),
        (Job::Founder, 1),
        (Job::Armorer, 1),
        (Job::Brewer, 1),
    ] {
        stock.workers[j as usize] = n;
    }
    let mut actors = vec![
        Start {
            hq: Some(Node { x: 30, y: 24 }),
            stock,
            sites,
            ..Default::default()
        },
        Start {
            hq: Some(Node { x: 51, y: 24 }),
            ..Default::default()
        },
    ];
    actors.swap(0, side);
    let enabled = [
        Smelter, Mint, Armory, Brewery, Fortress, IronMine, CoalMine, GoldMine,
    ]
    .into_iter()
    .fold(0, |mask, k| mask | (1 << k as usize));
    (
        w,
        rules,
        Mission {
            actors,
            chapter: 1,
            enabled,
            ..Default::default()
        },
    )
}

fn subject<'a>(run: &'a Replay, side: usize) -> &'a Logistics {
    if side == 0 {
        run.logistics().unwrap()
    } else {
        &run.campaign().unwrap().rivals[0].economy
    }
}

fn passage(side: usize, sustained: bool) {
    let end = 250000;
    let (mut w, rules, spec) = district(side, sustained);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    assert_eq!(run.campaign().unwrap().initial_failures, 0);
    let mut pilot = computer::Planner::default();
    let mut lost = None;
    let mut reinforced = None;
    let mut new_general = None;
    let mut replaced = None;
    let mut previous = 0;
    let mut late = [0; 3];
    for t in 1..=end {
        run.step();
        if side == 0 && t % 40 == 0 {
            run.automate_home(|c, net, l, _| {
                pilot.think(net, l, c.posts(), 0);
                c.sync_occupancy(net, l);
            });
        }
        let l = subject(&run, side);
        let c = run.campaign().unwrap();
        let p = l.production_stats();
        let post = l.building_at(POST).unwrap();
        let stationed = l.stationed(post, c.ranks(POST));
        let recruits = l.counts().trained;
        let home = l.management().reserve(0).0;
        if t % 25000 == 0 || t == end {
            let output =
                [Coal, Ore, Gold, Iron, Sword, Shield, Beer, Coin].map(|m| p.produced[m as usize]);
            let mut generals = 0;
            evaluation::record(side as u8, |s| generals = s.generals);
            if t >= 200000 {
                late[((t - 200000) / 25000) as usize] = generals;
            }
            eprintln!("sustained={sustained} generals={generals} seat={side} t={t} produced={output:?} spent={} recruits={recruits} promotions={} home={home} front={stationed:?} schools={} first={new_general:?} loss={lost:?} reinforcement={reinforced:?} replacement={replaced:?}",p.used[Coin as usize],p.promotions,l.works.academies.len());
        }
        if t % 1000 == 0 || t == end {
            let totals = Overview::count(run.logistics().unwrap(), l, Some(c));
            let fallen = c.casualties(side).unwrap();
            assert_eq!(
                Job::RANKS
                    .into_iter()
                    .map(|j| totals.workers[j as usize])
                    .sum::<u32>()
                    + fallen,
                recruits as u32
            );
            for m in [Coal, Ore, Gold, Iron, Sword, Shield, Beer, Coin] {
                let i = m as usize;
                assert_eq!(
                    p.produced[i],
                    p.used[i] + u64::from(totals.wares[i]),
                    "{m:?} at {t}"
                );
            }
            for m in [Sword, Shield, Beer] {
                assert_eq!(p.used[m as usize], recruits);
            }
        }
        if t == 25000 || t == 50000 {
            let bytes = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            let restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
            assert!(restored.checkpoint() == run.checkpoint());
            run = restored;
            continue;
        }
        if new_general.is_none()
            && l.workers()
                .any(|a| a.job == Job::General && a.duty == Duty::Returning)
        {
            new_general = Some(t);
        }
        if lost.is_none()
            && l.depot.stock.workers[Job::General as usize] > 0
            && home > 0
            && stationed.iter().sum::<usize>() == 3
        {
            // One controlled loss through the combat ledger. The opponent
            // gets no special attack order and the replacements must walk.
            let rank = stationed.iter().position(|&n| n > 0).unwrap();
            assert_eq!(c.flag_bands(run.world(), run.logistics().unwrap())(POST), 2);
            evaluation::record(side as u8, |s| s.landings.clear());
            previous = recruits;
            lost = Some(t);
            run.automate_home(|c, _, home, _| c.casualty(home, side as u8, POST, rank as u8));
        } else if lost.is_some() {
            assert!(home >= 1);
            if recruits > previous {
                replaced.get_or_insert(t);
            }
            let mut arrived = false;
            evaluation::record(side as u8, |s| arrived = s.landings.contains(&POST));
            if arrived && stationed[4] > 0 && stationed.iter().sum::<usize>() == 3 {
                reinforced.get_or_insert(t);
            }
        }
    }
    if sustained {
        assert!(late.windows(2).all(|a| a[0] < a[1]), "{late:?}");
    }
    assert!(new_general.is_some() && lost.is_some() && reinforced.is_some() && replaced.is_some());
}

#[test]
#[ignore = "three 250k military economies"]
fn academy_defense_soak() {
    for (side, sustained) in [(0, true), (1, true), (0, false)] {
        evaluation::DecisionLog::new(2).observing(|| passage(side, sustained));
    }
}

#[test]
#[ignore = "training capacity under two coin budgets"]
fn academy_capacity_tracks_demand() {
    for budget in [2, 64] {
        let (mut w, rules, mut spec) = district(1, true);
        spec.actors[1].stock.wares[Coin as usize] = budget;
        spec.actors[1].stock.workers[Job::Private as usize] = 60;
        let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
        let mut last = 0;
        let mut peak = 0;
        let mut peak_coins = 0;
        for t in 1..=50000 {
            run.step();
            let l = subject(&run, 1);
            let schools = l.works.academies.len();
            for &f in l.works.academies.keys() {
                let b = l.building(f).unwrap();
                let committed = b.stock[Coin as usize] + b.inbound[Coin as usize];
                assert!(committed <= 6);
                peak_coins = peak_coins.max(committed);
            }
            if t % 240 == 0 {
                let active = l
                    .works
                    .academies
                    .keys()
                    .map(|&f| l.trainees(f).0.iter().sum::<u8>())
                    .sum::<u8>();
                peak = peak.max(active);
            }
            if t % 10000 == 0 || schools != last {
                eprintln!("capacity budget={budget} t={t} schools={schools} stock={} privates={} generals={} produced={} spent={} occupants={:?}",
                    l.depot.stock.wares[Coin as usize],l.depot.stock.workers[Job::Private as usize], l.depot.stock.workers[Job::General as usize], l.production_stats().produced[Coin as usize],l.production_stats().used[Coin as usize],
                    l.works.academies.keys().map(|f|l.trainees(*f)).collect::<Vec<_>>());
                last = schools;
            }
        }
        let l = subject(&run, 1);
        assert!(l.depot.stock.workers[Job::General as usize] >= 40);
        assert_eq!(l.management().reserve(0), (1, 1));
        assert_eq!(peak, if budget == 2 { 12 } else { 24 });
        if budget == 64 {
            assert_eq!(peak_coins, 6);
        }
    }
}

#[test]
fn grain_yields_to_waiting_weapons_only_with_food_and_a_working_brewery() {
    let (_, rules, mut spec) = district(1, false);
    // Keep both shops on meadow away from the mining fixture's ridges.
    let mut w = World::new(72, 48).unwrap();
    let mill = Node { x: 26, y: 24 };
    let brewer = Node { x: 34, y: 24 };
    let a = &mut spec.actors[1];
    a.sites = vec![(mill, Mill), (brewer, Brewery)];
    a.stock.wares = [0; 31];
    a.stock.wares[Sword as usize] = 3;
    a.stock.wares[Shield as usize] = 3;
    // The scenario sets the existing shops. No new projects are needed.
    spec.enabled = (1 << Mill as u8) | (1 << Brewery as u8);
    let (mut n, _, mut c) = Campaign::start(&mut w, &rules, spec, fixture_stock()).unwrap();
    assert_eq!(c.initial_failures, 0);
    c.rivals[0].on_map(&mut n, |net, cpu, planner| {
        assert!(review_transport(net, cpu));
        assert!(review_transport(net, cpu));
        let m = cpu.building_at(mill).unwrap().flag;
        let b = cpu.building_at(brewer).unwrap().flag;
        for f in [m, b] {
            let shop = cpu.works.buildings.get_mut(&f).unwrap();
            shop.stage = Stage::Ready;
            shop.manned = true;
            cpu.works.index(f);
        }
        // An existing grain commitment ends the yield, as does a drop
        // in free meals. Water must already be in the building.
        for (bread, water, grain, expected) in [
            (6, 0, 0, true),
            (6, 1, 0, false),
            (6, 1, 1, true),
            (5, 1, 0, true),
            (6, 1, 0, false),
            (0, 1, 0, true),
        ] {
            cpu.tick += 240;
            cpu.depot.stock.wares[Bread as usize] = bread;
            let brewery = cpu.works.buildings.get_mut(&b).unwrap();
            brewery.stock[Water as usize] = water;
            brewery.stock[Grain as usize] = grain;
            planner.think(net, cpu, &Posts::default(), 0);
            assert_eq!(cpu.management().producing(m), expected);
            assert_eq!(cpu.depot.stock.wares[Bread as usize], bread);
        }
    });
}

#[test]
fn academy_and_all_four_rival_posts_compete_for_the_same_coin() {
    for kind in [Barracks, Guardhouse, Watchtower, Fortress] {
        let (_, rules, mut spec) = district(1, false);
        let mut world = World::new(72, 48).unwrap();
        let school = Node { x: 26, y: 24 };
        let a = &mut spec.actors[1];
        a.sites = vec![(POST, kind), (school, Academy)];
        a.stock.wares = [0; 31];
        a.stock.workers[Job::Private as usize] = 12;
        spec.enabled |= 1 << kind as u8;
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        assert_eq!(c.initial_failures, 0);
        c.rivals[0].on_map(&mut n, |net, cpu, planner| {
            assert!(review_transport(net, cpu));
            assert!(review_transport(net, cpu));
            let post = cpu.building_at(POST).unwrap().flag;
            let class = cpu.building_at(school).unwrap().flag;
            // Finish two paid sites and isolate delivery decisions from
            // personnel dispatch. The installed replay exercises both.
            for f in [post, class] {
                let b = cpu.works.buildings.get_mut(&f).unwrap();
                for m in [Board, Stone] {
                    b.built[m as usize] = b.cost(m);
                }
                assert!(cpu.build_step(f));
                cpu.works.buildings.get_mut(&f).unwrap().manned = true;
                cpu.works.index(f);
            }
            assert!(!cpu.management().coins(post));
            assert!(cpu.management().ordering(class));
            let review =
                |cpu: &mut Logistics, net: &mut Network, planner: &mut computer::Planner| {
                    cpu.tick += 240;
                    planner.think(net, cpu, &Posts::default(), 0);
                };
            review(cpu, net, planner);
            assert!(!cpu.management().coins(post));
            // Reopen local training with ample stock, as in an existing
            // save, then leave just one coin in the shared warehouse.
            cpu.depot.stock.wares[Coin as usize] = 4;
            review(cpu, net, planner);
            assert!(cpu.management().coins(post));
            cpu.depot.stock.wares[Coin as usize] = 1;
            review(cpu, net, planner);
            assert!(!cpu.management().coins(post), "{kind:?}");
            assert_eq!(cpu.destination(net, post, Coin), Some(class));
            cpu.request_nonindustrial(net);
            assert_eq!(cpu.building(class).unwrap().inbound[Coin as usize], 1);
            assert_eq!(cpu.building(post).unwrap().inbound[Coin as usize], 0);
            assert_eq!(cpu.available(Coin), 0);
            assert!(cpu.manage(1, Manage::Production(class, false)));
            review(cpu, net, planner);
            assert_eq!(cpu.available(Coin), 1);
            assert!(cpu.management().coins(post));
            cpu.request_nonindustrial(net);
            assert_eq!(cpu.building(post).unwrap().inbound[Coin as usize], 1);
        });
    }
}

#[test]
fn academy_bridges_mint_delivery_gaps_but_releases_an_unfunded_class() {
    let (mut w, rules, mut spec) = district(1, false);
    let school = Node { x: 34, y: 24 };
    let mint = Node { x: 34, y: 20 };
    let a = &mut spec.actors[1];
    a.sites
        .retain(|(_, kind)| matches!(kind, GoldMine | CoalMine));
    a.sites.extend([(school, Academy), (mint, Mint)]);
    a.stock.wares = [0; 31];
    // Isolate the ordinary occupancy order. The production soak covers
    // real pupils, travel, coin debits and graduations.
    let (mut n, _, mut c) = Campaign::start(&mut w, &rules, spec, fixture_stock()).unwrap();
    assert_eq!(c.initial_failures, 0);
    c.rivals[0].on_map(&mut n, |net, cpu, planner| {
        for _ in 0..4 {
            assert!(review_transport(net, cpu));
        }
        let f = cpu.building_at(school).unwrap().flag;
        let g = cpu.buildings().find(|b| b.kind == GoldMine).unwrap().flag;
        for b in cpu.works.buildings.values_mut() {
            b.stage = Stage::Ready;
            b.manned = b.kind != Academy;
        }
        cpu.works.academies.insert(f, BTreeSet::new());
        for (spent, gold, expected) in [(false, 0, 12), (true, 0, 0), (true, 1, 12)] {
            cpu.tick += 240;
            cpu.works.buildings.get_mut(&g).unwrap().exhausted = spent;
            cpu.depot.stock.wares[Gold as usize] = gold;
            cpu.depot.stock.wares[Coal as usize] = gold;
            planner.think(net, cpu, &Posts::default(), 0);
            assert_eq!(cpu.academy_target(f), expected);
        }
    });
}
