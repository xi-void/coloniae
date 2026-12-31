use super::*;
use crate::{
    assets::Map,
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
};
use std::path::PathBuf;
fn installation() -> PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}
fn fixture(chapter: u8, test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    let root = installation();
    let spec = if chapter <= 10 {
        Mission::load(&root, chapter)
    } else {
        Mission::world(&root, chapter - 10)
    }
    .unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let (mut n, mut l, mut c) = Campaign::start(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    )
    .unwrap();
    test(&mut n, &mut l, &mut c)
}

#[test]
#[ignore = "requires German Gold game files"]
fn all_roman_gate_graphs_fire_once_and_activate_their_map_object() {
    for chapter in 1..=10 {
        fixture(chapter, |net, l, c| {
            assert_eq!(c.rejected_sites(), 0, "chapter {chapter}");
            let (&id, trigger) = c.spec.events.iter().find(|(_, e)| e.counter == 99).unwrap();
            let Trigger::Owned(at) = trigger.trigger else {
                panic!("expected a territory objective")
            };
            // Isolate the installed gate pair independently of the earlier tutorial.
            c.active.fill(None);
            c.active[0] = Some(id);
            c.active[1] = Some(99);
            c.events(net, l);
            assert_eq!(c.result(), ResultState::Playing);
            net.state.claims.insert(at, 0);
            c.events(net, l);
            assert_eq!(c.result(), ResultState::Victory);
            assert_eq!(c.unlocked(), if chapter == 10 { 0 } else { 1 << chapter });
            assert!(c.diary().is_some());
            c.command(Order::Continue, net, l).unwrap();
            c.events(net, l);
            assert_eq!(c.counts[&99], 1);
            assert_eq!(net.queries().object(at), 0xc817, "chapter {chapter}");
        })
    }
}
#[test]
#[ignore = "requires German Gold game files"]
fn world_checks_require_human_survival_and_follow_local_successor_masks() {
    for chapter in 11..=19 {
        fixture(chapter, |net, l, c| {
            for i in 0..c.spec.players() as u8 {
                for j in 0..c.spec.players() as u8 {
                    assert_eq!(c.allied(i, j), i != j && i != 0 && j != 0);
                }
            }
            let mut rng = GameplayRng::new(0);
            let mut lose = c.clone();
            c.defeated = (1 << c.spec.players()) - 2;
            c.advance(net, l, 157, 158, &mut rng);
            assert_eq!(c.result(), ResultState::Playing);
            c.advance(net, l, 158, 159, &mut rng);
            assert_eq!(c.result(), ResultState::Victory);
            assert_eq!(c.unlocked(), c.spec.successors);
            lose.defeated = 1;
            lose.advance(net, l, 158, 159, &mut rng);
            assert_eq!(lose.result(), ResultState::Defeat);
            assert_eq!(lose.unlocked(), 0);
        })
    }
}
#[test]
#[ignore = "requires German Gold game files"]
fn first_chapter_stock_permission_diary_survey_and_restored_continuation() {
    let root = installation();
    let spec = Mission::load(&root, 1).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let depot = run.logistics().unwrap().depot();
    assert_eq!(
        (
            depot.stock.boards(),
            depot.stock.helpers(),
            depot.stock.workers[21]
        ),
        (15, 40, 4)
    );
    let flag = run.network().flag(depot.flag).unwrap().position;
    assert_eq!(depot.position, Node { x: 33, y: 38 });
    assert_eq!(flag, Node { x: 33, y: 39 });
    let c = run.campaign().unwrap();
    assert_eq!(c.enabled, (1 << 0) | (1 << 2) | (1 << 5));
    assert!(!c.permits(BuildingKind::Fortress));
    for _ in 0..12 {
        run.step();
    }
    assert!(run.campaign().unwrap().diary().is_none());
    run.step();
    assert_eq!(run.campaign().unwrap().diary(), Some(0));
    run.schedule(
        Stamp {
            tick: 14,
            sequence: 0,
        },
        Command::Campaign(Order::Continue),
    )
    .unwrap();
    run.schedule(
        Stamp {
            tick: 15,
            sequence: 0,
        },
        Command::Campaign(Order::Survey(flag)),
    )
    .unwrap();
    for _ in 0..3 {
        run.step();
    }
    assert_eq!(run.logistics().unwrap().expeditions().count(), 1);
    assert_eq!(run.logistics().unwrap().depot.stock.workers[21], 3);
    let bytes = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert!(run.logistics().unwrap().wildlife().next().is_some());
    assert_eq!(&bytes[8..10], &6u16.to_le_bytes());
    let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    let mut sounds = BTreeSet::new();
    for _ in 0..5000 {
        let l = run.logistics().unwrap();
        for e in l.expeditions().filter(|e| e.work.is_some()) {
            let frame = l.field_pose(e.id).unwrap();
            assert!(!frame.figure && matches!(frame.picture,314..=329|357..=363));
            sounds.insert(frame.sound);
        }
        run.step();
        restored.step();
    }
    assert!(sounds.contains(&6) && sounds.contains(&31));
    assert!(run.checkpoint() == restored.checkpoint());
    assert_eq!(run.logistics().unwrap().expeditions().count(), 0);
    assert_eq!(run.logistics().unwrap().field.sign_count(), 15);
    assert_eq!(run.logistics().unwrap().depot.stock.workers[21], 4);
}

#[test]
#[ignore = "requires German Gold game files"]
fn second_mission_computer_builds_and_delivers_across_restore() {
    let root = installation();
    let spec = Mission::load(&root, 2).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    for _ in 0..2500 {
        run.step();
    }
    let save = Save::capture(&run, "MISS201.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut resumed = Save::decode(&save).unwrap().resume(&run).unwrap();
    for _ in 0..5500 {
        run.step();
        resumed.step();
    }
    assert!(run.checkpoint() == resumed.checkpoint());
    let side = run.campaign().unwrap().opponents().next().unwrap();
    assert!(side.economy().built > 0);
    assert!(side.workers().count() > 1);
}

pub(super) fn synthetic(test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    settlements([12, 34], test)
}

pub(super) fn settlements<const N: usize>(
    actors: [i32; N],
    test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign),
) {
    coastal_map(actors, "synthetic", None, test)
}

pub(super) fn roman_coast(test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    // The world campaign uses a named map. Only Roman chapters expose
    // the seagoing recipe, so exercise its commands in that mode.
    coastal_map([12, 34], "", None, test)
}

pub(super) fn free_coast<const N: usize>(
    actors: [i32; N],
    test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign),
) {
    let mut f = FreeConfig::default();
    f.reset_roster(N as u8);
    f.explore = false;
    coastal_map(actors, "synthetic", Some(f), test)
}

fn coastal_map<const N: usize>(
    actors: [i32; N],
    world_map: &str,
    free: Option<FreeConfig>,
    test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign),
) {
    use crate::{assets::mission::Start, world::Ground};
    let mut world = World::new(64, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Water;
    for layer in [Layer::Lower, Layer::Right] {
        world.plane_mut(layer)[..8 * 64].fill(1)
    }
    world.plane_mut(Layer::Resources)[30 * 64 + 25] = 0x42;
    for x in [12, 47] {
        world.plane_mut(Layer::Lower)[9 * 64 + x] |= 0x40
    }
    let spec = Mission {
        chapter: u8::from(free.is_none()),
        free,
        world_map: world_map.into(),
        enabled: u32::MAX,
        successors: 2,
        actors: actors
            .map(|x| Start {
                hq: Some(Node { x, y: 14 }),
                ..Default::default()
            })
            .to_vec(),
        ..Default::default()
    };
    let (mut n, mut l, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
    test(&mut n, &mut l, &mut c)
}

fn fixture_stock() -> GoldStart {
    GoldStart {
        priorities: Priorities::new([10; 12], [70; 32], [0; 31]),
        scripts: crate::assets::Scripts::fixture().into(),
        inventory: Inventory::default(),
        speeds: [[8; 4], [16; 4], [20; 4]],
    }
}

#[test]
fn first_contact_works_in_either_order_without_a_current_observer() {
    synthetic(|net, l, c| {
        let at = c.rivals[0].economy.depot.position;
        c.contacts = 0;
        assert!(!c.seen(at));
        l.works.revealed.insert(at);
        c.borders(net, l);
        assert!(c.encountered(1) && c.visible(at));
        // Recreate the same claim after its land has already been seen.
        c.defeated = 2;
        c.borders(net, l);
        assert_eq!(net.queries().owner(at), None);
        c.contacts = 0;
        c.defeated = 0;
        c.borders(net, l);
        assert!(c.encountered(1) && c.visible(at));
    });
}

#[test]
fn hq_influence_and_wrapping_paths_respect_the_terrain() {
    synthetic(|net, l, c| {
        let at = l.depot.position;
        assert!(c.seen(at));
        assert_eq!(net.queries().owner(at), Some(0));
        assert_eq!(net.queries().owner(Node { x: 23, y: 14 }), None);
        assert_eq!(net.queries().owner(Node { x: 34, y: 14 }), Some(1));
        assert!(field::path(net, at, Node { x: 12, y: 4 }, 16, false).is_none());
        let start = Node { x: 63, y: 5 };
        let end = Node { x: 0, y: 5 };
        let plan = field::path(net, start, end, 1, true).unwrap();
        assert_eq!(plan, VecDeque::from([end]));
        let journey = field::Journey::new(start, VecDeque::from([at]));
        assert!(!journey.valid(net.base.world));
        let base = c.clone();
        c.domain.captured.insert(at, 7);
        assert!(c.rebind(&base, net, l, 0, false).is_err());
    })
}

#[test]
fn shipyard_consumes_thirteen_boards_before_a_builder_can_found_a_port() {
    roman_coast(|net, l, c| {
        let port = Node { x: 12, y: 9 };
        let dest = Node { x: 47, y: 9 };
        let yard = Node { x: 17, y: 11 };
        let mut f = None;
        for (n, kind) in [(port, BuildingKind::Harbor), (yard, BuildingKind::Shipyard)] {
            let id = l.found_site(net, 0, n, kind).unwrap();
            let b = l.works.buildings.get_mut(&id).unwrap();
            b.stage = Stage::Ready;
            b.manned = true;
            b.home = true;
            if n == port {
                let mut d = l.depot.clone();
                d.position = n;
                d.flag = id;
                l.stores.insert(id, d);
                f = Some(id);
            }
        }
        let dock = f.unwrap();
        c.command(Order::Ships(yard), net, l).unwrap();
        c.command(Order::Expedition(port), net, l).unwrap();
        assert!(c.preparing(dock));
        assert!(c.command(Order::Expedition(port), net, l).is_err());
        let work = l.building_at(yard).unwrap().flag;
        let id = l
            .new_worker(
                l.depot.flag,
                yard,
                Job::Shipwright,
                Direction::SouthEast,
                Duty::Workplace(work, Task::Inside),
            )
            .id;
        l.works.buildings.get_mut(&work).unwrap().assigned = Some(id);
        l.works.vacant.remove(&work);
        let mut rng = GameplayRng::new(0);
        for count in 1..=13 {
            l.works.buildings.get_mut(&work).unwrap().stock[1] = 1;
            for _ in 0..1100 {
                let t = l.tick + 1;
                l.advance(net, t, (t + 1) as u16, &mut rng);
                c.advance_yards(net, l, &mut rng);
                if l.works.production.used[1] == count && l.building(work).unwrap().home {
                    break;
                }
            }
            assert_eq!(c.ships().len(), usize::from(count == 13));
            assert_eq!(l.works.production.used[1], count);
        }
        l.store_mut(dock).stock.wares[1] = 4;
        l.store_mut(dock).stock.wares[2] = 6;
        for _ in 0..800 {
            c.maritime.advance(net, l, 99);
        }
        assert!(!c.ships()[0].expedition);
        // A second run of the same loading request can equip a builder.
        // Conversion and embarkation must account for exactly one worker.
        let mut conversion = c.clone();
        let mut economy = l.clone();
        let mut roads = Network {
            base: net.base,
            state: net.state.clone(),
        };
        let stock = &mut economy.store_mut(dock).stock;
        stock.workers[HELPER] = 1;
        stock.wares[Material::Hammer as usize] = 1;
        conversion.maritime.advance(&mut roads, &mut economy, 99);
        let stock = &economy.store(dock).stock;
        assert_eq!(stock.workers[Job::Builder as usize], 0);
        assert_eq!(stock.workers[HELPER], 0);
        assert_eq!(stock.wares[Material::Hammer as usize], 0);
        for _ in 0..1000 {
            conversion.maritime.advance(&mut roads, &mut economy, 99);
            if conversion.ships()[0].expedition {
                break;
            }
        }
        assert!(conversion.ships()[0].expedition);
        assert_eq!(economy.store(dock).stock, Inventory::default());
        assert_eq!(
            economy.works.production.equipped[Material::Hammer as usize],
            1
        );

        let stock_before_builder = l.store(dock).stock.clone();
        l.store_mut(dock).stock.workers[Job::Builder as usize] = 1;
        for _ in 0..1000 {
            c.maritime.advance(net, l, 99);
            if c.ships()[0].expedition {
                break;
            }
        }
        assert!(c.ships()[0].expedition);
        assert_eq!(l.store(dock).stock, stock_before_builder);
        assert!(c
            .command(Order::Explore(1, Direction::West), net, l)
            .is_err());
        let mut old = c.clone();
        old.command(Order::Sail(dest), net, l).unwrap();
        let courses = c.courses(net, 0);
        let side = courses.iter().position(|&n| n == Some(dest)).unwrap();
        c.command(Order::Explore(0, Direction::ALL[side]), net, l)
            .unwrap();
        assert_eq!(old.ships(), c.ships());
        assert!(c.command(Order::Found, net, l).is_err());
        assert_eq!(net.queries().owner(dest), None);
        let mut crossings = 0;
        for _ in 0..1000 {
            c.maritime.advance(net, l, 99);
            let ship = &c.ships()[0];
            if ship.landed() {
                assert_eq!(ship.remaining(), 0);
                break;
            }
            if ship.remaining() == 240 {
                crossings += 1;
            }
            assert!(ship.sailing());
            assert!(c.command(Order::Land(0), net, l).is_err());
        }
        assert!(crossings > 1);
        assert!(c.ships()[0].landed());
        use crate::logistics::mail::Notice;
        let mail = l
            .mailbox()
            .letters
            .iter()
            .map(|m| m.notice)
            .collect::<Vec<_>>();
        assert_eq!(
            mail,
            [Notice::ShipBuilt, Notice::ExpeditionReady, Notice::Landed]
        );
        assert!(c.command(Order::Land(1), net, l).is_err());
        c.command(Order::Land(0), net, l).unwrap();
        assert!(c.command(Order::Found, net, l).is_err());
        assert!(!c.ships()[0].expedition);
        let b = l.building_at(dest).unwrap();
        assert_eq!(b.stage, Stage::Construction);
        assert_eq!((b.stock[1], b.stock[2]), (4, 6));
        assert_eq!(l.workers[&b.assigned.unwrap()].job, Job::Builder);
    })
}

#[test]
#[ignore = "requires German Gold game files"]
fn all_campaigns_resume_traffic_and_wildlife_across_a_decay_boundary() {
    let root = installation();
    let rules = WorldRules::load(&root).unwrap();
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    for index in 1..=19 {
        let spec = if index <= 10 {
            Mission::load(&root, index)
        } else {
            Mission::world(&root, index - 10)
        }
        .unwrap();
        let name = spec.path();
        let mut map = Map::load(&root.join(&name)).unwrap();
        let mut run = Replay::mission(&mut map.world, &rules, spec, start.clone(), 1234).unwrap();
        let advance = |run: &mut Replay| {
            if run.campaign().unwrap().diary().is_some() {
                let tick = run.simulation().ticks() + 1;
                run.schedule(
                    Stamp { tick, sequence: 0 },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
            run.step()
        };
        for _ in 0..481 {
            advance(&mut run);
        }
        let capture = |r: &Replay| {
            Save::capture(r, &name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap()
        };
        let mut twin = Save::decode(&capture(&run)).unwrap().resume(&run).unwrap();
        for t in 482..=540 {
            assert_eq!(advance(&mut run), advance(&mut twin), "{name} tick {t}");
        }
        assert!(run.checkpoint() == twin.checkpoint(), "{name}");
        assert!(capture(&run) == capture(&twin), "{name}");
    }
}

#[test]
fn rival_extraction_uses_one_deposit_and_legacy_withdrawals_are_cumulative() {
    synthetic(|net, _, campaign| {
        let at = Node { x: 25, y: 30 };
        let mut rng = GameplayRng::new(1);
        let mut mine = |n: &mut Network| fields::extract(n, at, BuildingKind::CoalMine, &mut rng);
        assert!(mine(net));
        campaign.rivals[0].on_map(net, |view, _, _| {
            assert_eq!(view.queries().resource(at), 0x41);
            assert!(mine(view));
        });
        assert!(!mine(net));
        assert_eq!(net.queries().resource(at), 0x40);
        assert!(campaign.rivals[0].topology.resources.is_empty());
        net.state.resources.insert(at, 0x41);
        merge_deposits(net, BTreeMap::from([(at, 0x41)])).unwrap();
        assert_eq!(net.queries().resource(at), 0x40);
        merge_deposits(net, BTreeMap::from([(at, 0x40)])).unwrap();
        assert_eq!(net.queries().resource(at), 0x40);
        assert!(merge_deposits(net, BTreeMap::from([(at, 0x49)])).is_err());
    })
}

#[test]
#[ignore = "requires German Gold game files"]
fn map_starts_precede_scripted_hqs_and_old_campaigns_keep_their_roster() {
    let root = installation();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    for chapter in [1, 4, 6, 7, 9] {
        let fresh = Mission::load(&root, chapter).unwrap();
        let scripted = Mission::scripted(&root, chapter).unwrap();
        let changed: Vec<_> = fresh
            .actors
            .iter()
            .zip(&scripted.actors)
            .enumerate()
            .filter_map(|(i, (a, b))| (a.hq != b.hq).then_some(i))
            .collect();
        let expected: &[usize] = match chapter {
            1 | 4 => &[0],
            6 => &[1],
            9 => &[0, 1],
            _ => &[],
        };
        assert_eq!(changed, expected, "chapter {chapter}");
        if chapter == 7 {
            assert_eq!(fresh.actors[2].hq, Some(Node { x: 40, y: 54 }));
        }
        let name = fresh.path();
        for spec in [scripted, fresh] {
            let mut original = Map::load(&root.join(&name)).unwrap();
            let mut run = Replay::mission(
                &mut original.world,
                &rules,
                spec.clone(),
                stock.clone(),
                1234,
            )
            .unwrap();
            run.step();
            let bytes = Save::capture(&run, &name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            let save = Save::decode(&bytes).unwrap();
            let restored = save.mission_base(&root).unwrap().unwrap();
            assert_eq!(restored.actors, spec.actors);
            let mut map = Map::load(&root.join(&name)).unwrap();
            let base =
                Replay::mission(&mut map.world, &rules, restored, stock.clone(), 1234).unwrap();
            let mut twin = save.resume(&base).unwrap();
            for _ in 0..50 {
                assert_eq!(run.step(), twin.step());
            }
            assert!(run.checkpoint() == twin.checkpoint());
        }
    }
}

#[test]
fn mail_enemy_spread_reports_real_human_loss_once() {
    synthetic(|net, l, c| {
        c.borders(net, l);
        let before = l.depot.land;
        let target = Node { x: 27, y: 14 };
        let rival = &mut c.rivals[0];
        let mut view = Network {
            base: net.base,
            state: std::mem::take(&mut rival.topology),
        };
        let f = rival
            .economy
            .found_site(&mut view, 1, target, BuildingKind::Guardhouse)
            .unwrap();
        rival.topology = view.state;
        let other = rival.economy.works.buildings.get_mut(&f).unwrap();
        other.stage = Stage::Ready;
        other.manned = true;
        c.borders(net, l);
        assert!(l.depot.land < before);
        c.borders(net, l);
        assert_eq!(l.mailbox().serial(), 1);
        let letter = l.mailbox().letters[0];
        assert_eq!(letter.notice, crate::logistics::mail::Notice::LostLand);
        assert_eq!((letter.at, letter.builder), (Some(target), 1));
        assert!(c.rivals[0].economy.mailbox().letters.is_empty());
    })
}

mod barriers;
mod defense;
mod mining;
mod production;
mod road_occupancy;
mod seafaring;
mod siting;
mod tools;

#[test]
#[ignore = "requires installed Gold missions"]
fn roman_iv_bears_spawn_walk_rest_and_resume_including_pre_restoration_saves() {
    use crate::world::Ground;

    let root = installation();
    let spec = Mission::load(&root, 4).unwrap();
    let name = spec.path();
    let rules = WorldRules::load(&root).unwrap();
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    assert!(!start.scripts.huntable(0));
    assert!(!start.scripts.species.contains(&0));
    assert_eq!(start.scripts.animal_gait[0], (0, 2));
    let mut m = Map::load(&root.join(&name)).unwrap();
    let mut run = Replay::mission(&mut m.world, &rules, spec.clone(), start.clone(), 1234).unwrap();
    let bears = |run: &Replay| {
        run.logistics()
            .unwrap()
            .wildlife()
            .filter(|(_, a)| a.kind == 0)
            .map(|(id, a)| (id, *a))
            .collect::<Vec<_>>()
    };
    let expected = [(8, 17), (16, 11), (24, 7), (40, 7), (45, 14), (43, 13)]
        .map(|(x, y)| Node { x, y })
        .into_iter()
        .collect::<BTreeSet<_>>();
    let positions = |run: &Replay| {
        bears(run)
            .into_iter()
            .map(|(_, a)| a.node)
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(positions(&run), expected);
    assert_eq!(run.logistics().unwrap().wildlife().count(), 21);
    assert!(run
        .campaign()
        .unwrap()
        .opponents()
        .all(|l| l.wildlife().next().is_none()));

    let capture = |r: &Replay| {
        Save::capture(r, &name, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let restore = |r: &Replay| Save::decode(&capture(r)).unwrap().resume(&run).unwrap();
    // Model the old startup filter while retaining the installed RTX fingerprint.
    let mut old = spec;
    old.animals.retain(|&(_, kind)| kind != 0);
    let mut prior = Map::load(&root.join(&name)).unwrap();
    let mut original = Replay::mission(&mut prior.world, &rules, old, start, 1234).unwrap();
    for _ in 0..17 {
        original.step();
    }
    let migrated = restore(&original);
    assert_eq!(positions(&migrated), expected);
    assert_eq!(migrated.simulation(), original.simulation());
    assert!(migrated
        .logistics()
        .unwrap()
        .wildlife()
        .filter(|(_, a)| a.kind != 0)
        .eq(original.logistics().unwrap().wildlife()));
    let resumed = restore(&migrated);
    assert_eq!(resumed.checkpoint(), migrated.checkpoint());
    assert_eq!(bears(&resumed).len(), 6);

    run.step();
    assert!(bears(&run).iter().any(|(_, a)| a.motion.is_some()));
    let mut twin = Save::decode(&capture(&run)).unwrap().resume(&run).unwrap();
    let mut directions = BTreeSet::new();
    let mut rested = false;
    for tick in 2..=2048 {
        assert_eq!(run.step(), twin.step());
        let animals = bears(&run);
        assert_eq!(animals.len(), 6);
        for (_, a) in animals {
            if let Some(motion) = a.motion {
                assert!(run
                    .network()
                    .queries()
                    .terrain(a.node)
                    .0
                    .contains(&Ground::Snow));
                assert_eq!(run.world().neighbour(motion.from, a.facing), a.node);
                directions.insert(a.facing as u8);
            }
            if a.rest > 0 {
                rested = true;
                assert_eq!(a.frame, 0);
                assert!(a.motion.is_none());
            }
        }
        if tick % 257 == 0 {
            assert_eq!(run.checkpoint(), twin.checkpoint());
            twin = Save::decode(&capture(&run)).unwrap().resume(&run).unwrap();
        }
    }
    assert!(rested);
    assert_eq!(directions.len(), 6);
    assert_eq!(capture(&run), capture(&twin));
}

#[test]
#[ignore = "requires installed Gold missions"]
fn world_animal_trailers_wrap_and_old_saves_retain_their_population() {
    let root = installation();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    for (chapter, before, full, sample) in [
        (5, 92, 134, Node { x: 7, y: 16 }),
        (8, 107, 137, Node { x: 115, y: 44 }),
    ] {
        let spec = Mission::world(&root, chapter).unwrap();
        let name = spec.path();
        let mut map = Map::load(&root.join(&name)).unwrap();
        let run =
            Replay::mission(&mut map.world, &rules, spec.clone(), stock.clone(), 1234).unwrap();
        let actors = |r: &Replay| {
            r.logistics()
                .unwrap()
                .wildlife()
                .map(|(id, a)| (id, *a))
                .collect::<Vec<_>>()
        };
        assert_eq!(actors(&run).len(), full);
        assert!(actors(&run)
            .iter()
            .any(|(_, a)| a.node == sample && matches!(a.kind, 1 | 2)));
        let mut prior = Map::load(&root.join(&name)).unwrap();
        prior.world.animals = prior.world.animal_starts(true).collect();
        let mut old = Replay::mission(&mut prior.world, &rules, spec, stock.clone(), 1234).unwrap();
        assert_eq!(actors(&old).len(), before);
        for _ in 0..17 {
            old.step();
        }
        let restore = |r: &Replay| {
            let bytes = Save::capture(r, &name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            Save::decode(&bytes).unwrap().resume(&run).unwrap()
        };
        let mut loaded = restore(&old);
        assert_eq!(actors(&old), actors(&loaded));
        assert_eq!(old.simulation(), loaded.simulation());
        let mut twin = restore(&loaded);
        for _ in 0..128 {
            assert_eq!(loaded.step(), twin.step());
        }
        assert_eq!(loaded.checkpoint(), twin.checkpoint());
    }
}
