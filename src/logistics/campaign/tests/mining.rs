//! Two isolated ridges. Neither flags, mines nor signs are scripted.
use super::*;
use crate::{assets::mission::Start, world::Ground};
use BuildingKind::*;

const RIDGES: [Node; 2] = [Node { x: 25, y: 20 }, Node { x: 36, y: 20 }];

fn mountain(w: &mut World, p: Node, tag: u8) {
    let index = |p: Node| (p.x + 64 * p.y) as usize;
    use Direction::*;
    for (layer, at) in [
        (Layer::Lower, p.adjacent(NorthEast)),
        (Layer::Right, p),
        (Layer::Lower, p),
        (Layer::Right, p.adjacent(West)),
        (Layer::Lower, p.adjacent(NorthWest)),
        (Layer::Right, p.adjacent(NorthWest)),
    ] {
        w.plane_mut(layer)[index(at)] = 1;
    }
    w.plane_mut(Layer::Resources)[index(p)] = tag;
}

fn district(tag: u8, kind: BuildingKind) -> (World, WorldRules, Mission, Vec<Node>) {
    let mut w = World::new(64, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Mountain1;
    let mut rock = Vec::new();
    for center in RIDGES {
        let start = rock.len();
        rock.push(center);
        rock.extend(fields::nearby(&w, center, 1));
        for &p in &rock[start..] {
            mountain(&mut w, p, tag);
        }
    }
    let mut stock = Inventory::default();
    for (m, n) in [
        (Material::Board, 32),
        (Material::Bread, 60),
        (Material::Pickaxe, 2),
        (Material::Hammer, 1),
    ] {
        stock.wares[m as usize] = n;
    }
    stock.workers[Job::Helper as usize] = 24;
    stock.workers[Job::Builder as usize] = 2;
    let spec = Mission {
        chapter: 1,
        enabled: 1 << kind as u8,
        actors: vec![
            Start {
                hq: Some(Node { x: 6, y: 20 }),
                ..Default::default()
            },
            Start {
                hq: Some(Node { x: 30, y: 20 }),
                stock,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    (w, rules, spec, rock)
}

fn restore<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = Save::capture(run, "MISS200.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(&bytes[8..10], &17u16.to_le_bytes());
    let saved = Save::decode(&bytes).unwrap();
    assert_eq!(saved.encode().unwrap(), bytes);
    let restored = saved.resume(run).unwrap();
    assert!(restored.checkpoint() == run.checkpoint());
    restored
}

fn trial(kind: BuildingKind, tag: u8, sign: u8, seed: u32, end: u64) {
    let (mut w, rules, spec, rock) = district(tag, kind);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), seed).unwrap();
    let product = kind.output().unwrap();
    let mut marks = BTreeSet::new();
    let mut next = 0;
    let mut walk = None;
    let mut dig = None;
    let mut marked = None;
    let mut foundations = Vec::new();
    let mut exhaustion = None;
    let mut first = BTreeMap::new();
    let mut cargo = BTreeMap::new();
    let mut twin: Option<(u64, Replay<'_>)> = None;
    for tick in 1..=end {
        run.step();
        if let Some((until, ref mut copy)) = twin {
            copy.step();
            if tick == until {
                assert!(copy.checkpoint() == run.checkpoint());
                twin = None;
            }
        }
        let c = run.campaign().unwrap();
        let l = &c.rivals[0].economy;
        let mut checkpoint = false;
        if tick == 1 {
            assert_eq!(l.field_orders.len(), 1);
            checkpoint = true;
        }
        if let Some(actor) = l.expeditions().next() {
            assert_eq!(actor.job, Job::Geologist);
            if actor.at != l.depot.position {
                walk.get_or_insert(tick);
            }
            if actor.work.is_some_and(|(entry, _)| entry == 3507) && dig.is_none() {
                dig = Some(tick);
                checkpoint = true;
            }
            for &at in &rock {
                if l.signs_at(at).is_some_and(|(k, _)| k == sign) {
                    marks.insert(at);
                    marked.get_or_insert(tick);
                }
            }
        }
        for b in l.buildings() {
            if b.exhausted && exhaustion.is_none() {
                exhaustion = Some(tick);
                checkpoint = true;
            }
            if !foundations.iter().any(|&(_, at)| at == b.position) {
                assert_eq!(b.kind, kind);
                assert!(marks
                    .iter()
                    .any(|&n| territory::distance(run.world(), n, b.position) <= 2));
                assert_eq!(run.network().queries().owner(b.position), Some(1));
                if !foundations.is_empty() {
                    assert!(exhaustion.is_some());
                }
                foundations.push((tick, b.position));
            }
        }
        for (id, ware) in l.wares().filter(|(_, w)| w.material == product) {
            let mine = l.building(ware.source).unwrap();
            assert!(mine.staffed());
            assert_eq!(mine.kind, kind);
            cargo.insert(id, mine.position);
        }
        let received = l.depot.stock.wares[product as usize];
        if received > next {
            assert_eq!(received, next + 1);
            next = received;
            let ids: Vec<_> = cargo
                .keys()
                .copied()
                .filter(|&id| l.ware(id).is_none())
                .collect();
            assert_eq!(ids.len(), 1);
            let at = cargo.remove(&ids[0]).unwrap();
            first.entry(at).or_insert((tick, ids[0]));
        }
        if checkpoint {
            twin = Some((tick + 40, restore(&run)));
        }
        if tick == 100000 {
            assert!(!first.is_empty());
        }
    }
    let c = run.campaign().unwrap();
    let l = &c.rivals[0].economy;
    let stats = l.production_stats();
    eprintln!("MINING {kind:?} seed={seed} end={end} walk={walk:?} dig={dig:?} sign={marked:?} foundations={foundations:?} exhausted={exhaustion:?} receipts={first:?} stored={next}");
    assert!(walk.unwrap() < dig.unwrap() && dig.unwrap() < marked.unwrap());
    assert_eq!(foundations.len(), 2);
    assert_eq!(first.len(), 2);
    assert!(first[&foundations[0].1].0 <= 100000);
    assert!(first[&foundations[1].1].0 > exhaustion.unwrap());
    assert!(territory::distance(run.world(), foundations[0].1, foundations[1].1) > 4);
    assert!(c.found.is_empty());
    assert!(cargo.is_empty());
    assert_eq!(stats.equipped[Material::Hammer as usize], 1);
    assert_eq!(stats.equipped[Material::Pickaxe as usize], 2);
    assert_eq!(stats.produced[product as usize], u64::from(next));
    assert_eq!(stats.used[Material::Bread as usize], u64::from(next));
    assert_eq!(stats.extracted, u64::from(next));
    let left = rock
        .iter()
        .map(|&n| u64::from(run.network().queries().resource(n) & 7))
        .sum::<u64>();
    assert_eq!(
        left + stats.extracted,
        rock.len() as u64 * u64::from(tag & 7)
    );
    assert_eq!(l.depot.stock.wares[Material::Board as usize], 24);
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    assert_eq!(l.buildings().filter(|b| b.exhausted).count(), 2);
}

#[test]
fn discovered_ore_reaches_a_store_and_a_spent_mine_is_replaced() {
    trial(IronMine, 0x49, 0, 1234, 35000);
}

#[test]
fn a_staffed_fortress_opens_its_outer_ridge_for_survey() {
    let (_, rules, mut spec, _) = district(0, IronMine);
    let mut w = World::new(64, 48).unwrap();
    let post = Node { x: 31, y: 14 };
    let ridge = Node { x: 30, y: 4 };
    assert_eq!(territory::direct(post, ridge), 10);
    let opponent = &mut spec.actors[1];
    opponent.sites.push((post, Fortress));
    opponent.stock.wares[Material::Stone as usize] = 20;
    opponent.stock.workers[Job::Private as usize] = 4;
    mountain(&mut w, ridge, 0x4f);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    assert_eq!(run.network().queries().owner(ridge), None);
    let mut reported = false;
    for _ in 0..25000 {
        run.step();
        let l = &run.campaign().unwrap().rivals[0].economy;
        if l.signs_at(ridge).is_some_and(|(k, _)| k == 0) {
            assert!(l.building_at(post).unwrap().staffed());
            assert_eq!(run.network().queries().owner(ridge), Some(1));
            reported = true;
        }
        if l.building_at(ridge).is_some() {
            assert!(reported);
        }
        if l.depot.stock.wares[Material::Ore as usize] > 0 {
            assert_eq!(l.building_at(ridge).unwrap().kind, IronMine);
            return;
        }
    }
    panic!("outer ridge failed to supply ore");
}

#[test]
fn survey_can_precede_a_construction_opening_but_a_mine_cannot() {
    let (mut w, rules, mut spec, _) = district(0x49, IronMine);
    spec.actors[1].sites = [26, 30, 34].map(|x| (Node { x, y: 24 }, Woodcutter)).into();
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    run.automate_home(|c, net, home, _| {
        c.rivals[0].on_map(net, |view, cpu, _| {
            for _ in 0..3 {
                assert!(review_transport(view, cpu));
            }
            assert!(cpu
                .buildings()
                .all(|b| view.walk_component(b.flag) == view.walk_component(cpu.depot.flag)));
        });
        c.sync_occupancy(net, home);
    });
    run.step();
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.buildings().count(), 3);
    assert_eq!(l.field_orders.len(), 1);
    let mut twin = restore(&run);
    let mut surveyed = false;
    for _ in 0..12000 {
        assert_eq!(run.step(), twin.step());
        let l = &run.campaign().unwrap().rivals[0].economy;
        let open = l.buildings().filter(|b| b.stage != Stage::Ready).count();
        assert!(open <= 3);
        surveyed |= l.field.sign_count() > 0 && l.economy().built == 0;
        if l.buildings().any(|b| b.kind == IronMine) {
            assert!(surveyed);
            assert!(l.economy().built > 0);
            assert!(run.checkpoint() == twin.checkpoint());
            return;
        }
    }
    panic!("no mine after the builders finished");
}

#[test]
#[ignore = "250k extraction and exhaustion from two deposits"]
fn extraction_soak() {
    for seed in [1234, 42, 8675309] {
        for (kind, tag, sign) in [
            (IronMine, 0x49, 0),
            (CoalMine, 0x41, 2),
            (GoldMine, 0x51, 1),
            (GraniteMine, 0x59, 3),
        ] {
            trial(kind, tag, sign, seed, 250000);
        }
    }
}

#[test]
fn hidden_ore_cannot_affect_any_action_before_a_report() {
    let (mut a, rules, spec, rock) = district(0x4f, IronMine);
    let (mut b, _, _, _) = district(0, IronMine);
    let mut rich = Replay::mission(&mut a, &rules, spec.clone(), fixture_stock(), 42).unwrap();
    let mut dry = Replay::mission(&mut b, &rules, spec, fixture_stock(), 42).unwrap();
    for tick in 1..=10000 {
        assert_eq!(rich.step(), dry.step());
        let x = &rich.campaign().unwrap().rivals[0];
        let y = &dry.campaign().unwrap().rivals[0];
        if rock
            .iter()
            .any(|&p| x.economy.signs_at(p) != y.economy.signs_at(p))
        {
            assert!(
                x.economy.buildings().next().is_none() && y.economy.buildings().next().is_none()
            );
            eprintln!("First distinguishing sign at {tick}");
            return;
        }
        // Includes flag positions, committed roads, orders, workers, signs,
        // inventories and planner state. Only the immutable resource plane differs.
        assert!(
            x == y,
            "different before a geologist's observation at {tick}"
        );
        assert!(rich.simulation() == dry.simulation());
    }
    panic!("missing physical discovery");
}

#[test]
fn barren_ridges_stay_quiet_after_expiry_and_reload() {
    let (mut w, rules, spec, _) = district(0, IronMine);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    let mut orders = 0;
    let mut last = 0;
    let mut signs = 0;
    let mut pending = false;
    for tick in 1..=40000 {
        run.step();
        let l = &run.campaign().unwrap().rivals[0].economy;
        let queued = !l.field_orders.is_empty();
        if queued && !pending {
            orders += 1;
            last = tick;
        }
        pending = queued;
        signs = signs.max(l.field.sign_count());
        assert_eq!(l.buildings().count(), 0);
        if tick == 25000 {
            assert_eq!(l.field.sign_count(), 0);
            run = restore(&run);
        }
    }
    eprintln!("Barren orders={orders} last={last} peak_signs={signs}");
    assert!(orders >= 2 && signs >= 15 && last < 15000);
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    assert_eq!(l.depot.stock.wares[Material::Board as usize], 32);
    assert_eq!(l.depot.stock.wares[Material::Pickaxe as usize], 2);
}

#[test]
fn no_survey_road_when_a_permitted_and_staffable_mine_is_impossible() {
    for case in 0..4 {
        let (mut w, rules, mut spec, _) = district(0x4f, IronMine);
        let stock = &mut spec.actors[1].stock;
        match case {
            0 => spec.enabled = 0,
            1 => stock.wares[Material::Hammer as usize] = 0,
            2 => stock.wares[Material::Pickaxe as usize] = 0,
            _ => stock.wares[Material::Bread as usize] = 0,
        }
        let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 42).unwrap();
        for _ in 0..5000 {
            run.step();
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        assert_eq!(l.prospect, Default::default());
        assert_eq!(l.buildings().count(), 0);
        assert!(l.field_orders.is_empty());
        assert_eq!(l.production_stats().extracted, 0);
    }
}

#[test]
fn gaining_the_second_ridge_reopens_a_barren_district() {
    let (mut w, rules, spec, rock) = district(0, IronMine);
    for p in &rock[7..] {
        w.plane_mut(Layer::Resources)[(p.x + 64 * p.y) as usize] = 0x49;
    }
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    // Isolate the observation change. Withhold the eastern district
    // from both maps until long after the first expedition has returned.
    let east: Vec<_> = fields::nearby(run.world(), RIDGES[1], 3)
        .chain([RIDGES[1]])
        .collect();
    let border = |run: &mut Replay, open: bool| {
        run.automate_home(|c, net, _, _| {
            for claims in [&mut net.state.claims, &mut c.rivals[0].topology.claims] {
                for &n in &east {
                    // An absent override would expose the underlying HQ claim.
                    claims.insert(n, if open { 1 } else { 7 });
                }
            }
        });
    };
    border(&mut run, false);
    assert_eq!(run.network().queries().owner(RIDGES[1]), None);
    for _ in 0..20000 {
        run.step();
    }
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    assert_eq!(l.field.sign_count(), 0);
    assert_eq!(l.buildings().count(), 0);
    border(&mut run, true);
    assert_eq!(run.network().queries().owner(RIDGES[1]), Some(1));
    for _ in 0..15000 {
        run.step();
    }
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.buildings().count(), 1);
    assert!(east.contains(&l.buildings().next().unwrap().position));
    assert!(l.depot.stock.wares[Material::Ore as usize] > 0);
}

#[test]
fn corrupt_survey_envelopes_are_rejected_even_with_a_fresh_checksum() {
    let (mut w, rules, spec, _) = district(0, IronMine);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 42).unwrap();
    run.step();
    let original = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    for pos in [18, 22] {
        let mut bytes = original.clone();
        bytes[pos] = 255;
        let checksum = crc32fast::hash(&bytes[18..]);
        bytes[14..18].copy_from_slice(&checksum.to_le_bytes());
        assert!(Save::decode(&bytes).is_err());
    }
}

#[test]
fn lost_survey_flag_can_be_saved_on_the_tick_of_capture() {
    let (mut w, rules, spec, _) = district(0x49, IronMine);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    run.step();
    let flag = run.campaign().unwrap().rivals[0].economy.field_orders[0].0;
    for _ in 0..2000 {
        run.step();
        if run.campaign().unwrap().rivals[0]
            .economy
            .expeditions()
            .any(|a| a.work.is_some())
        {
            break;
        }
    }
    // Border loss happens after field work, with no intervening worker tick.
    run.automate_home(|c, net, home, _| {
        c.rivals[0].on_map(net, |view, cpu, _| {
            let actor = cpu.expeditions().next().unwrap();
            assert!(actor.work.is_some());
            cpu.lose_junction(view, flag);
            assert_eq!(cpu.workers[&actor.id].node, actor.at);
            assert_eq!(cpu.workers[&actor.id].job, Job::Geologist);
        });
        c.sync_occupancy(net, home);
    });
    let actor = run.campaign().unwrap().rivals[0]
        .economy
        .expeditions()
        .next()
        .unwrap();
    let mut twin = restore(&run);
    assert_eq!(run.step(), twin.step());
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.workers[&actor.id].duty, Duty::Returning);
    assert_eq!(l.workers[&actor.id].node, actor.at);
    for _ in 1..600 {
        assert_eq!(run.step(), twin.step());
    }
    assert!(run.checkpoint() == twin.checkpoint());
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.production_stats().equipped[Material::Hammer as usize], 1);
    assert_eq!(
        l.depot.stock.workers[Job::Geologist as usize]
            + l.workers().filter(|w| w.job == Job::Geologist).count() as u16,
        1
    );
}

#[test]
fn a_lost_entrance_releases_the_mine_but_a_road_cut_is_repaired() {
    for lost in [false, true] {
        let (mut w, rules, spec, _) = district(0x41, CoalMine);
        let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
        for _ in 0..8000 {
            run.step();
            if run.campaign().unwrap().rivals[0]
                .economy
                .buildings()
                .any(|b| b.kind == CoalMine)
            {
                break;
            }
        }
        let mut original = None;
        run.automate_home(|c, net, home, _| {
            c.rivals[0].on_map(net, |view, cpu, _| {
                let b = cpu.buildings().find(|b| b.kind == CoalMine).unwrap();
                original = Some(b.position);
                let f = b.flag;
                let gate = view.flag(f).unwrap().position;
                let exits = view.flag(f).unwrap().exits;
                for r in exits.into_iter().flatten() {
                    cpu.edit(view, 1, Edit::RemoveRoad(r)).unwrap();
                }
                if lost {
                    view.state.claims.insert(gate, 0);
                }
            });
            if lost {
                let gate = net
                    .base
                    .world
                    .neighbour(original.unwrap(), Direction::SouthEast);
                net.state.claims.insert(gate, 0);
            }
            c.sync_occupancy(net, home);
        });
        let mut twin = restore(&run);
        for _ in 0..18000 {
            assert_eq!(run.step(), twin.step());
            let l = &run.campaign().unwrap().rivals[0].economy;
            if l.depot.stock.wares[Material::Coal as usize] > 0 {
                break;
            }
        }
        assert!(run.checkpoint() == twin.checkpoint());
        let l = &run.campaign().unwrap().rivals[0].economy;
        assert!(l.depot.stock.wares[Material::Coal as usize] > 0);
        let mines: Vec<_> = l.buildings().filter(|b| b.kind == CoalMine).collect();
        assert_eq!(mines.len(), 1);
        assert_eq!(mines[0].position != original.unwrap(), lost);
        assert_eq!(l.demolition_losses(), &[0; 31]);
    }
}

#[test]
fn a_report_across_the_border_requires_a_legal_mine_within_reach() {
    // Limit this fixture to a single reported seam in a mountain district.
    for known in [false, true] {
        let (mut w, rules, mut spec, _) = district(0, CoalMine);
        let seam = RIDGES[0];
        w.plane_mut(Layer::Resources)[(seam.x + 64 * seam.y) as usize] = 0x47;
        spec.actors[1].stock.wares[Material::Hammer as usize] = 0;
        let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
        run.automate_home(|c, net, home, _| {
            c.rivals[0].on_map(net, |v, cpu, _| {
                if known {
                    // This is a remembered geologist sign. No access to
                    // underground resources is available to the planner.
                    let mut prospect = Prospect::default();
                    prospect.remember_for_test(seam);
                    cpu.prospect = prospect;
                }
                v.state.claims.insert(seam, 0);
            });
            net.state.claims.insert(seam, 0);
            c.sync_occupancy(net, home);
        });
        for _ in 0..8000 {
            run.step();
            let l = &run.campaign().unwrap().rivals[0].economy;
            if l.depot.stock.wares[Material::Coal as usize] > 0 {
                break;
            }
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        assert_eq!(l.depot.stock.wares[Material::Coal as usize] > 0, known);
        assert_eq!(l.buildings().count(), usize::from(known));
        if known {
            let mine = l.buildings().next().unwrap();
            let q = run.network().queries();
            assert!(territory::distance(run.world(), mine.position, seam) <= 2);
            assert_eq!(q.owner(mine.position), Some(1));
            assert_eq!(
                q.owner(run.world().neighbour(mine.position, Direction::SouthEast)),
                Some(1)
            );
        }
    }
}
