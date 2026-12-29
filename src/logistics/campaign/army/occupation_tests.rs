use super::*;

#[test]
#[ignore = "requires German Gold and optional private S2_OCCUPATION_SAVE"]
fn miss202_inland_fortress_fills_during_freight_without_a_command() {
    use crate::{
        assets::Map,
        sim::{
            replay::{
                save::{Save, Scenario},
                Replay,
            },
            Pacer,
        },
        world::WorldRules,
    };
    let Some(path) = std::env::var_os("S2_OCCUPATION_SAVE") else {
        eprintln!("Set S2_OCCUPATION_SAVE to an isolated copy of the tick 8201 save.");
        return;
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(path).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(
        u32::from_le_bytes(bytes[14..18].try_into().unwrap()),
        0x45e6de2e
    );
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let at = Node { x: 23, y: 104 };
    let mut end = None;
    for speed in [1, 2, 4, 8] {
        let save = Save::decode(&bytes).unwrap();
        let name = save.map().to_owned();
        let mut run = save.resume(&base).unwrap();
        let l = run.logistics().unwrap();
        let c = run.campaign().unwrap();
        let b = l.building_at(at).unwrap();
        assert_eq!(l.tick(), 8201);
        assert_eq!(b.kind, BuildingKind::Fortress);
        assert_eq!(c.flag_bands(run.world(), l)(at), 0);
        assert_eq!(l.management().occupation_settings(), [100, 30, 100]);
        assert_eq!(l.occupation(b.flag, 0), 9);
        assert_eq!(l.stationed(b, c.ranks(at)), [2, 1, 0, 0, 0]);
        assert_eq!(
            Job::RANKS.map(|j| l.depot.stock.workers[j as usize]),
            [15, 5, 3, 0, 0]
        );
        assert_eq!(
            l.hiring(run.network(), b.flag, Job::Private),
            Ok(l.depot.flag)
        );
        assert_eq!(
            road_path(run.network(), l.depot.flag, b.flag)
                .unwrap()
                .len(),
            10
        );
        let mut clock = Pacer::default();
        let mut launches = Vec::new();
        let mut arrivals = Vec::new();
        let mut freight = BTreeSet::new();
        for _ in 0..640 / speed {
            for _ in 0..clock.advance(crate::sim::TICK * speed) {
                assert!(run.step().is_empty());
                let l = run.logistics().unwrap();
                let c = run.campaign().unwrap();
                let p = &c.military.posts;
                let here = l.garrison_inside(l.building_at(at).unwrap(), Some(c));
                let coming = p.inbound.iter().filter(|r| r.destination == at).count();
                assert!(here + coming <= 9);
                if here + coming > 3 + launches.len() {
                    launches.push(l.tick() - 8201);
                }
                if here > 3 + arrivals.len() {
                    arrivals.push(l.tick() - 8201);
                }
                if let Some(id) = l.depot.gate {
                    assert!(!p.departing(run.world(), l).contains(&l.depot.flag));
                    if l.workers[&id].duty == Duty::Porter {
                        freight.insert(id);
                    }
                }
                if speed != 1 && matches!(l.tick(), 8206 | 8241 | 8401) {
                    let before = run.checkpoint();
                    let copy = Save::capture(&run, &name, Scenario::Settlement)
                        .unwrap()
                        .encode()
                        .unwrap();
                    run = Save::decode(&copy).unwrap().resume(&base).unwrap();
                    assert!(before == run.checkpoint());
                }
            }
        }
        println!(
            "{speed}x departures {launches:?} arrivals {arrivals:?} porters {}",
            freight.len()
        );
        assert_eq!(run.simulation().ticks(), 8841);
        assert_eq!(arrivals.len(), 6);
        assert!(launches[0] <= 32);
        assert!(freight.len() >= 6);
        assert!(launches.windows(2).all(|pair| pair[1] - pair[0] >= 16));
        assert!(run.checkpoint() == *end.get_or_insert_with(|| run.checkpoint()));
    }
}

#[test]
fn flag_band_selects_the_only_effective_slider_at_every_setting() {
    use BuildingKind::*;
    // On the same row, rival HQs 25, 20 and 15 steps east select
    // interior, middle and frontier respectively. Never edit the flag.
    let at = Node { x: 19, y: 14 };
    for kind in [Barracks, Guardhouse, Watchtower, Fortress] {
        super::super::tests::synthetic(|net, l, c| {
            let f = super::evacuation_tests::staffed_site(net, l, at, kind);
            l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..7 {
                l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
            }
            c.borders(net, l);
            l.depot.stock.workers[Job::Private as usize] = 12;
            let mut rng = GameplayRng::new(1);
            let mut tick = 0u64;
            for (x, band) in [(44, 0), (39, 1), (34, 2), (44, 0)] {
                c.rivals[0].economy.depot.position = Node { x, y: 14 };
                let row = 4 + band;
                // The other rows stay at maximum even when the effective
                // one is at zero. Lower and refill with the same roster.
                for i in 4..=6 {
                    for _ in 0..10 {
                        l.manage(0, Manage::Military(i, true));
                    }
                }
                for level in (0..=10).rev().chain(1..=10) {
                    let before = l.management().occupation_settings();
                    let target = level * 10;
                    let current = l.management().military(row);
                    if target != current {
                        assert!(l.manage(0, Manage::Military(row, target > current)));
                    }
                    assert_eq!(l.management().military(row), target);
                    assert_eq!(c.flag_bands(net.base.world, l)(at), band);
                    let want = usize::from((kind.garrison() * level / 10).max(1));
                    assert_eq!(l.occupation(f, band) as usize, want);
                    // Use the ordinary occupation and road handlers. Keep the
                    // rival fixed so its AI cannot change this band's distance.
                    l.occupation_changed(net, Some(c), before, 1);
                    // The initial fill can require eight sequential launches,
                    // followed by nine 16-tick edges for the last arrival.
                    let settle = if level == 10 { 448 } else { 192 };
                    for _ in 0..settle {
                        tick += 1;
                        let frame = (tick % 11520) as u16;
                        l.advance_home(net, tick, frame, &mut rng, Some(c.posts()));
                        if review_due(frame) {
                            c.reinforce(net, l);
                        }
                        c.military.posts.march(net, l);
                    }
                    assert_eq!(
                        l.garrison_inside(l.building(f).unwrap(), Some(c)),
                        want,
                        "{kind:?} band {band} at {target}%"
                    );
                    assert!(c.military.posts.inbound.is_empty());
                }
            }
        });
    }
}

#[test]
fn reclassification_and_casualty_restore_demand_while_a_site_is_supplied() {
    super::super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let f = super::evacuation_tests::staffed_site(net, l, at, BuildingKind::Fortress);
        let site = Node { x: 8, y: 14 };
        l.found_site(net, 0, site, BuildingKind::Woodcutter)
            .unwrap();
        for (dir, n) in [(Direction::East, 7), (Direction::West, 4)] {
            l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..n {
                l.edit(net, 0, Edit::Step(dir)).unwrap();
            }
        }
        c.borders(net, l);
        c.rivals[0].economy.depot.position = Node { x: 39, y: 14 };
        c.military.posts.ranks.insert(at, vec![0]);
        l.depot.stock.workers[Job::Private as usize] = 8;
        l.depot.stock.workers[Job::Helper as usize] = 2;
        l.depot.stock.workers[Job::Builder as usize] = 1;
        l.depot.stock.wares[Material::Board as usize] = 2;
        let mut rng = GameplayRng::new(1);
        for tick in 1..=800 {
            if tick == 64 {
                assert_eq!(c.flag_bands(net.base.world, l)(at), 1);
                assert_eq!(l.garrison_inside(l.building(f).unwrap(), Some(c)), 2);
                c.rivals[0].economy.depot.position = Node { x: 34, y: 14 };
                assert_eq!(c.flag_bands(net.base.world, l)(at), 2);
            }
            if tick == 256 {
                c.casualty(l, 0, at, 0);
            }
            let frame = tick as u16;
            l.advance_home(net, tick, frame, &mut rng, Some(c.posts()));
            if review_due(frame) {
                c.reinforce(net, l);
            }
            c.military.posts.march(net, l);
            let here = l.garrison_inside(l.building(f).unwrap(), Some(c));
            let coming = c.posts().travelling(0).count();
            assert!(here + coming <= 9);
            assert_eq!(
                here + coming
                    + usize::from(l.depot.stock.workers[Job::Private as usize])
                    + usize::from(tick >= 256),
                10
            );
        }
        assert_eq!(l.garrison_inside(l.building(f).unwrap(), Some(c)), 9);
        assert!(l.building_at(site).unwrap().built[1] > 0);
        assert_eq!(l.counts.recruited, 2);
    });
}

#[test]
fn roster_includes_reinforcement_after_resident_and_claim_are_lost() {
    super::super::tests::synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        super::evacuation_tests::staffed_site(net, l, at, BuildingKind::Barracks);
        c.casualty(l, 0, at, 0);
        let before = Overview::count(l, l, Some(c));
        let other = Overview::count(l, &c.rivals[0].economy, Some(c));
        c.military.posts.ranks.insert(at, vec![0]);
        assert!(!c.domain.origins.contains_key(&at));
        let mut expected = before;
        expected.workers[Job::Private as usize] += 1;
        assert_eq!(Overview::count(l, l, Some(c)), expected);
        assert_eq!(Overview::count(l, &c.rivals[0].economy, Some(c)), other);
        c.domain
            .origins
            .insert(at, (0, BuildingKind::Barracks.radius()));
        assert_eq!(Overview::count(l, l, Some(c)), expected);
    });
}
