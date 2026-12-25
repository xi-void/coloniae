use super::*;
use crate::{
    assets::{Map, Scripts},
    sim::replay::save::{Save, Scenario},
    world::Ground,
};

fn stocked() -> GoldStart {
    let mut inventory = Inventory::default();
    inventory.workers[Job::Private as usize] = 3;
    inventory.workers[Job::General as usize] = 2;
    inventory.wares[Material::Coin as usize] = 5;
    inventory.wares[Material::Gold as usize] = 4;
    GoldStart {
        inventory,
        speeds: [[10; 4]; 3],
        scripts: Scripts::fixture().into(),
        priorities: Priorities::new([10; 12], [80; 32], [0; 31]),
    }
}

#[test]
fn graph_frames_use_cumulative_coins_and_include_reserves_once() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (n, mut l) =
        Logistics::found(&mut world, &rules, Node { x: 16, y: 16 }, stocked()).unwrap();
    l.initialize_reserve();
    l.fill_reserve();
    assert_eq!(l.management().reserve(4), (1, 1));
    let land = u32::from(l.depot().land());
    let mut run = Replay::prepared(n, l, 1234);
    for _ in 0..178 {
        run.step();
    }
    assert!(run.logistics().unwrap().history().is_empty());
    let before = run.checkpoint();
    assert_eq!(run.overview().workers[Job::Private as usize], 3);
    assert!(run.checkpoint() == before);
    run.step();
    let h = run.logistics().unwrap().history();
    assert_eq!(h.row(0, 0).values, [land, 1, 5, 9, 13, 5, 0, 0]);
    assert_eq!(h.row(0, 0).wares, [0; 14]);
    assert_eq!(h.row(0, 1), &StatRow::default());
    assert_eq!(h.row(1, 0), &StatRow::default());
}

#[test]
fn rival_charts_follow_their_own_inventory_across_resume() {
    use crate::assets::{mission::Start, Mission};
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(96, 48).unwrap();
    let spec = Mission {
        chapter: 1,
        enabled: u32::MAX,
        actors: [(12, 6), (40, 4), (70, 9)]
            .map(|(x, coins)| {
                let mut stock = Inventory::default();
                stock.wares[Material::Coin as usize] = coins;
                Start {
                    hq: Some(Node { x, y: 14 }),
                    stock,
                    ..Default::default()
                }
            })
            .to_vec(),
        ..Default::default()
    };
    let mut run = Replay::mission(&mut world, &rules, spec, stocked(), 1234).unwrap();
    for _ in 0..551 {
        run.step();
    }
    let bytes = Save::capture(&run, "test.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut resumed = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    for _ in 551..719 {
        run.step();
        resumed.step();
    }
    assert_eq!(resumed.checkpoint(), run.checkpoint());
    let players = std::iter::once(resumed.logistics().unwrap())
        .chain(resumed.campaign().unwrap().opponents());
    let coins: Vec<_> = players
        .map(|l| {
            let last = l.history().row(1, 0).values[5];
            assert_eq!(last, l.history().row(0, 3).values[5]);
            last
        })
        .collect();
    assert_eq!(coins, [6, 4, 9]);
}

#[test]
fn chart_uses_one_vote_per_completed_kind_even_with_repeated_buildings() {
    use BuildingKind::*;
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (_, mut l) =
        Logistics::found(&mut world, &rules, Node { x: 16, y: 16 }, stocked()).unwrap();
    let mut totals = Overview::default();
    totals.buildings[Mill as usize] = 3;
    totals.buildings[Sawmill as usize] = 1;
    totals.sites[Bakery as usize] = 1;
    totals.buildings[Smelter as usize] = 1;
    l.works.starting_rates[Mill as usize] = 91;
    l.works.starting_rates[Sawmill as usize] = 30;
    assert_eq!(totals.comparison(&l)[6], 60);
    totals.buildings[Shipyard as usize] = 1;
    assert_eq!(totals.comparison(&l)[6], 40);
    // Spending or losing a coin reduces inventory, never accumulated gold.
    totals.wares[Material::Coin as usize] = 2;
    l.works.production.used[Material::Coin as usize] = 2;
    l.lost[Material::Coin as usize] = 1;
    assert_eq!(totals.comparison(&l)[5], 5);
}

#[test]
fn four_scales_roll_forward_newest_first_and_bound_history() {
    let mut h = History::default();
    for n in 1..=64 {
        h.output(Material::Fish);
        h.output(Material::Grain);
        h.output(Material::Sword);
        let frame = (n * 180) % 11520;
        h.sample(frame, [u32::from(n); 8]);
    }
    for (scale, count) in [40, 16, 4, 1].into_iter().enumerate() {
        assert_eq!(h.series[scale].len(), count);
        assert_eq!(h.row(scale, 0).wares[3], 2 << (2 * scale));
        assert_eq!(h.row(scale, 0).wares[12], 1 << (2 * scale));
        assert_eq!(h.row(scale, 0).values[0], 64);
        assert_eq!(h.row(scale, count), &StatRow::default());
    }
    assert_eq!(h.row(0, 39).values[0], 25);
    h.pending[4] = 45_000;
    h.sample(180, [0; 8]);
    h.pending[4] = 45_000;
    h.sample(360, [0; 8]);
    h.sample(540, [0; 8]);
    h.sample(720, [0; 8]);
    assert_eq!(h.row(1, 0).wares[4], 65_535);
    assert_eq!(h.row(1, 0).wares[3], 0);
    assert_eq!(h.row(1, 1).wares[3], 8);
}

#[test]
fn invalid_lengths_rates_and_future_samples_are_rejected() {
    let mut history = History::default();
    history.sample(180, [0; 8]);
    assert!(!history.valid(178));
    assert!(history.valid(179));
    history.series[0][0].values[6] = 101;
    assert!(!history.valid(179));
    history.series[0][0].values[6] = 99;
    history.series[0].resize(41, StatRow::default());
    assert!(!history.valid(100_000));
}

#[test]
#[ignore = "requires German Gold game files"]
fn two_long_intervals_match_physical_output_across_a_mid_sample_restore() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let exe = std::fs::read(root.join("S2.EXE")).unwrap();
    for kind in BuildingKind::ALL {
        assert_eq!(
            kind.in_productivity_chart(),
            exe[0x1cb480..0x1cb494].contains(&(kind as u8))
        );
    }
    let mut map = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        &rules,
        map.start.unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_economy(&mut run).unwrap();
    let mut restored: Option<Replay<'_>> = None;
    let mut prior = [[0u64; 14]; 4];
    let mut periods = [0; 4];
    let mut saw_site = false;
    for tick in 1..=23_039 {
        run.step();
        let l = run.logistics().unwrap();
        let h = l.history();
        if let Some(other) = &mut restored {
            other.step();
        } else if tick > 7_200 && h.pending != [0; 14] {
            let data = Save::capture(&run, ECONOMY_MAP, Scenario::Economy)
                .unwrap()
                .encode()
                .unwrap();
            assert_eq!(data[8], 8);
            let copy = Save::decode(&data).unwrap().resume(&run).unwrap();
            assert_eq!(copy.checkpoint(), run.checkpoint());
            restored = Some(copy);
        }
        let frame = run.simulation().frame();
        if !frame.is_multiple_of(180) {
            continue;
        }
        let live = run.overview();
        saw_site |= live.sites.iter().sum::<u32>() != 0;
        let mut current = [0u64; 14];
        for material in Material::ALL {
            let group = exe[0x1cb4b8 + 5 * material as usize + 4];
            current[group as usize] += l.production_stats().produced[material as usize];
        }
        for (i, p) in PERIODS.into_iter().enumerate() {
            if frame.is_multiple_of(p) {
                let expected = std::array::from_fn(|j| current[j] - prior[i][j]);
                let latest = h.row(i, 0);
                assert_eq!(
                    latest.wares.map(u64::from),
                    expected,
                    "scale {i}, tick {tick}"
                );
                assert_eq!(latest.values[1], live.buildings.iter().sum());
                assert_eq!(latest.values[2], live.workers.iter().sum());
                assert_eq!(latest.values[3], live.wares.iter().sum());
                if let Some(other) = &restored {
                    assert_eq!(other.logistics().unwrap().history().row(i, 0), latest);
                }
                prior[i] = current;
                periods[i] += 1;
            }
        }
    }
    assert_eq!(periods, [128, 32, 8, 2]);
    assert!(saw_site && prior[3][3] > 0);
    assert!(run.overview().buildings.iter().sum::<u32>() > 1);
    assert_eq!(run.checkpoint(), restored.unwrap().checkpoint());
    eprintln!(
        "AKARTE07 ticks=23039 samples={periods:?} produced={:?}",
        prior[3]
    );
}
