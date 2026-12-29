use super::*;
use crate::{
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
    world::Ground,
};

#[test]
fn gold_work_average_uses_integer_truncation_and_saturation() {
    assert_eq!(productivity(0, 40), 40);
    assert_eq!(productivity(40, 0), 26);
    assert_eq!(productivity(84, 40), 96);
    assert_eq!(productivity(86, 40), 100);
}

fn station<'a>(
    world: &'a mut World,
    rules: &'a WorldRules,
    kind: BuildingKind,
) -> (Network<'a>, Logistics, FlagId) {
    let start = GoldStart {
        inventory: Inventory::default(),
        speeds: [[10; 4]; 3],
        scripts: Scripts::fixture().into(),
        priorities: Priorities::new([10; 12], [80; 32], [0; 31]),
    };
    let (mut n, mut l) = Logistics::found(world, rules, Node { x: 16, y: 16 }, start).unwrap();
    let at = Node { x: 22, y: 16 };
    let f = l
        .place_site(
            &mut n,
            0,
            kind,
            (at, at.adjacent(Direction::SouthEast), false),
        )
        .unwrap();
    let id = l
        .new_worker(
            l.depot.flag,
            at,
            kind.job(),
            Direction::NorthWest,
            Duty::Workplace(f, Task::Inside),
        )
        .id;
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.stage = Stage::Ready;
    b.completed = Some(0);
    b.home = true;
    b.manned = true;
    b.assigned = Some(id);
    l.works.vacant.remove(&f);
    l.works.index(f);
    (n, l, f)
}

#[test]
fn product_and_statistics_tables_are_distinct() {
    let displayed: Vec<_> = BuildingKind::ALL
        .into_iter()
        .filter(|k| k.shows_productivity())
        .collect();
    assert_eq!(displayed.len(), 23);
    assert_eq!(
        displayed
            .into_iter()
            .filter(|k| !k.sampled_productivity())
            .collect::<Vec<_>>(),
        [DonkeyBreeder, Smelter, Shipyard, Academy]
    );
    for k in [
        Forester, Lookout, Catapult, Barracks, Fortress, Harbor, Storehouse,
    ] {
        assert!(!k.shows_productivity());
    }
}

#[test]
fn exhausted_sites_reset_rate_immediately_but_starved_mines_do_not() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    for kind in [
        Fishery,
        Quarry,
        Well,
        IronMine,
        CoalMine,
        GoldMine,
        GraniteMine,
    ] {
        let mut world = World::new(32, 32).unwrap();
        let (mut n, mut l, f) = station(&mut world, &rules, kind);
        let mut rng = GameplayRng::new(17);
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.productivity = 78;
        b.work_done = 7;
        if kind.size() == Size::Mine {
            l.production(&mut n, &mut rng, false);
            let b = l.works.buildings.get_mut(&f).unwrap();
            assert_eq!(b.blocked, Some(Blocker::NoFood));
            assert_eq!((b.productivity, b.work_done), (78, 7));
            b.stock[Material::Fish as usize] = 1;
        }
        l.production(&mut n, &mut rng, false);
        let b = l.building(f).unwrap();
        assert_eq!(b.blocked, Some(Blocker::Exhausted), "{kind:?}");
        assert_eq!((b.productivity, b.work_done), (0, 0));
    }
}

#[test]
fn stop_mid_batch_counts_work_and_delivery_then_decays() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (mut n, mut l, f) = station(&mut world, &rules, Mill);
    let mut rng = GameplayRng::new(17);
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.productivity = 33;
    b.stock[Material::Grain as usize] = 1;
    l.production(&mut n, &mut rng, false);
    assert!(l.manage(0, Manage::Production(f, false)));
    for _ in 0..Mill.steps() {
        l.production(&mut n, &mut rng, false);
    }
    assert_eq!(l.building(f).unwrap().work_done, 12);
    l.production(&mut n, &mut rng, false);
    assert_eq!(l.building(f).unwrap().work_done, 13);
    // The worker is still outside with the flour on the next visit.
    l.production(&mut n, &mut rng, false);
    assert_eq!(l.building(f).unwrap().work_done, 14);
    l.works.buildings.get_mut(&f).unwrap().home = true;
    for expected in [36, 24] {
        l.production(&mut n, &mut rng, true);
        let b = l.building(f).unwrap();
        assert_eq!((b.productivity, b.work_done), (expected, 0));
    }
}

#[test]
fn farmer_away_keeps_working_beyond_the_minimum_batch_length() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (mut n, mut l, f) = station(&mut world, &rules, Farm);
    let mut rng = GameplayRng::new(17);
    for _ in 0..6 {
        l.production(&mut n, &mut rng, false);
    }
    let b = l.building(f).unwrap();
    assert!(b.started.is_some() && !b.home);
    assert_eq!(b.step, Farm.steps() - 1);
    assert_eq!(b.work_done, 12);
}

#[test]
fn first_staffing_inherits_the_last_pairwise_sample_but_returns_do_not() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (mut n, mut l, f) = station(&mut world, &rules, Mill);
    let mut rng = GameplayRng::new(17);
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.manned = false;
    b.home = false;
    let mut w = l.workers.remove(&b.assigned.unwrap()).unwrap();
    for (x, rate) in [(10, 17), (14, 100), (18, 90)] {
        let at = Node { x, y: 12 };
        let other = l
            .place_site(
                &mut n,
                0,
                Mill,
                (at, at.adjacent(Direction::SouthEast), false),
            )
            .unwrap();
        let b = l.works.buildings.get_mut(&other).unwrap();
        b.productivity = rate;
        if x != 18 {
            b.stage = Stage::Ready;
            assert!(l.manage(0, Manage::Production(other, false)));
        }
    }
    l.works.sample_productivity();
    assert_eq!(l.works.starting_rates[Mill as usize], 54);
    l.workplace(&mut n, &mut w, f, Task::Enter, &mut rng);
    assert_eq!(l.building(f).unwrap().productivity, 54);
    l.works.starting_rates[Mill as usize] = 14;
    l.works.buildings.get_mut(&f).unwrap().home = false;
    l.workplace(&mut n, &mut w, f, Task::Enter, &mut rng);
    assert_eq!(l.building(f).unwrap().productivity, 54);
}

#[test]
fn restaffing_unsampled_kinds_obeys_the_statistics_flag() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    for (kind, expected) in [(Shipyard, 44), (Smelter, 0), (DonkeyBreeder, 0)] {
        let mut world = World::new(32, 32).unwrap();
        let (mut n, mut l, f) = station(&mut world, &rules, kind);
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.manned = false;
        b.home = false;
        b.productivity = 44;
        let mut w = l.workers.remove(&b.assigned.unwrap()).unwrap();
        let mut rng = GameplayRng::new(17);
        l.production(&mut n, &mut rng, true);
        assert_eq!(l.building(f).unwrap().productivity, 44);
        l.works.sample_productivity();
        l.workplace(&mut n, &mut w, f, Task::Enter, &mut rng);
        assert_eq!(l.building(f).unwrap().productivity, expected, "{kind:?}");
    }
}

fn snapshot(run: &Replay<'_>) -> Vec<u8> {
    Save::capture(run, "test.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn independent_work_and_sample_clocks_survive_save_and_resume() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let (n, mut l, f) = station(&mut world, &rules, Mill);
    l.works.buildings.get_mut(&f).unwrap().productivity = 40;
    let mut run = Replay::prepared(n, l, 1234);
    let rates = |run: &Replay<'_>| {
        let l = run.logistics().unwrap();
        (
            l.building(f).unwrap().productivity,
            l.works.starting_rates[Mill as usize],
        )
    };
    // Current runs acquire a graph sample before the first rate update.
    // Start with a genuine v1 checkpoint while neither has occurred.
    while run.simulation().frame() < 170 {
        run.step();
    }
    assert_eq!(rates(&run), (40, 0));
    let legacy = snapshot(&run);
    assert_eq!(legacy[8], 1);
    let mut resumed = Save::decode(&legacy).unwrap().resume(&run).unwrap();
    for (frame, expected) in [
        (399, (40, 40)),
        (957, (40, 40)),
        (958, (26, 40)),
        (1199, (26, 26)),
    ] {
        while run.simulation().frame() < frame {
            run.step();
            resumed.step();
        }
        assert_eq!(rates(&run), expected);
        assert_eq!(run.checkpoint(), resumed.checkpoint());
        let bytes = snapshot(&run);
        assert_eq!(bytes[8], 8);
        resumed = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert_eq!(run.checkpoint(), resumed.checkpoint());
    }
}

#[test]
fn invalid_sample_ranges_and_ineligible_kinds_are_rejected() {
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    for (kind, rate) in [
        (Mill as usize, 101),
        (24, 1),
        (Forester as usize, 1),
        (Shipyard as usize, 1),
    ] {
        let mut world = World::new(32, 32).unwrap();
        let (n, mut l, _) = station(&mut world, &rules, Mill);
        l.works.starting_rates[kind] = rate;
        let run = Replay::prepared(n, l, 1234);
        assert!(Save::decode(&snapshot(&run)).is_err());
    }
}
