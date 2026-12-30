//! Exercise the player command and native checkpoint boundary during evacuation.
use super::*;

fn remove(at: Node, entrance: FlagId) -> Command {
    Command::Demolish {
        at,
        entrance,
        remove_flag: false,
    }
}

fn demolish(run: &mut Replay, at: Node) -> FlagId {
    let b = run.logistics().unwrap().building_at(at).unwrap();
    let entrance = b.flag;
    let finished = b.stage == Stage::Ready;
    assert_eq!(send(run, remove(at, entrance)), Outcome::Campaign(Ok(())));
    assert!(run.logistics().unwrap().building(entrance).is_none());
    let object = run.network().queries().object(at);
    if finished {
        assert_eq!(object & 0xfc00, 0xdc00);
    } else {
        assert_eq!(object, 0);
    }
    assert_eq!(
        run.network().flag_at(at.adjacent(SouthEast)),
        Some(entrance)
    );
    entrance
}

fn until(run: &mut Replay, condition: impl Fn(&Logistics) -> bool) {
    for _ in 0..15_000 {
        if condition(run.logistics().unwrap()) {
            return;
        }
        run.step();
    }
    panic!("worker phase not reached");
}

fn continue_identically(run: &mut Replay, ticks: usize) {
    let mut resumed = resume_copy(run);
    for _ in 0..ticks {
        assert_eq!(run.step(), resumed.step());
        let l = run.logistics().unwrap();
        l.validate(run.network(), l.tick()).unwrap();
    }
    assert_eq!(run.checkpoint(), resumed.checkpoint());
}

fn balanced(run: &Replay) {
    let l = run.logistics().unwrap();
    let used = l.economy();
    for (m, count) in [(Board, used.boards_used), (Stone, used.stones_used)] {
        let i = m as usize;
        assert_eq!(
            u64::from(l.depot.stock.wares[i]) + l.demolition_losses()[i] + count,
            12
        );
    }
    assert_eq!(l.wares().count(), 0);
    assert_eq!(l.depot.stock.workers[Job::Builder as usize], 1);
    l.works.check_demand();
}

#[test]
fn isolated_cancellation_keeps_flag_clears_footprint_and_refuses_hq() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 12, 12);
    let home = run.logistics().unwrap().depot.flag;
    assert!(!run.can_demolish(START));
    assert!(matches!(
        send(&mut run, remove(START, home)),
        Outcome::Campaign(Err(_))
    ));
    let f = build(&mut run, SITE, Fortress);
    assert!(!run
        .logistics()
        .unwrap()
        .can_demolish(run.network(), 1, SITE));
    assert_eq!(demolish(&mut run, SITE), f);
    assert!(matches!(
        send(&mut run, remove(SITE, f)),
        Outcome::Campaign(Err(_))
    ));
    for d in [West, NorthWest, NorthEast] {
        assert!(!run.network().queries().site(SITE.adjacent(d)).marked);
    }
    assert_eq!(build(&mut run, SITE, Fortress), f);
    continue_identically(&mut run, 100);
}

#[test]
fn cancelled_at_every_handoff_preserves_stock_and_returns_the_builder() {
    for phase in 0..6 {
        let (mut w, r) = flat();
        let mut run = single(&mut w, &r, supplied(Mill), Mill);
        until(&mut run, |l| match phase {
            0 => l
                .workers()
                .any(|w| w.job == Job::Builder && w.motion.is_some()),
            1 => l.workers().any(|w| w.porter() && w.cargo.is_some()),
            2 => l.workers().any(|w| w.pickup.is_some()),
            3 => l.workers().any(|w| {
                matches!(w.duty, Duty::Serve(_)) && w.cargo.is_some() && w.motion.is_some()
            }),
            4 => l.workers().any(|w| w.entering.is_some()),
            _ => l
                .building_at(SITE)
                .is_some_and(|b| b.stage == Stage::Construction && b.built[1] > 0),
        });
        let f = demolish(&mut run, SITE);
        assert!(run.network().flag(f).unwrap().exits[West as usize].is_some());
        continue_identically(&mut run, 2_500);
        balanced(&run);
    }
}

#[test]
fn demolishing_a_catapult_counts_stored_ammo_once_and_recalls_the_entering_carrier() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Catapult), Catapult);
    until(&mut run, |l| {
        let b = l.building_at(SITE).unwrap();
        b.stage == Stage::Ready
            && b.stock[Stone as usize] == 1
            && l.workers().any(|w| w.entering == Some(b.flag))
    });
    let in_hand = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| w.entering.is_some())
        .unwrap()
        .cargo
        .unwrap();
    demolish(&mut run, SITE);
    let l = run.logistics().unwrap();
    assert_eq!(l.demolition_losses()[Stone as usize], 1);
    assert_eq!(l.ware(in_hand).unwrap().material, Stone);
    continue_identically(&mut run, 2500);
    let l = run.logistics().unwrap();
    assert_eq!(l.economy().stones_used, 2);
    assert_eq!(l.production_stats().used[Stone as usize], 0);
    assert_eq!(l.demolition_losses()[Stone as usize], 1);
    balanced(&run);
}

#[test]
fn demolition_preserves_an_outdoor_workers_identity_and_harvest() {
    let (mut w, r) = flat();
    set(&mut w, TARGET, 0xc430);
    let mut run = single(&mut w, &r, supplied(Woodcutter), Woodcutter);
    until(&mut run, |l| {
        l.workers()
            .any(|w| w.job == Job::Woodcutter && w.cargo.is_some())
    });
    let actor = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| w.job == Job::Woodcutter)
        .unwrap();
    let (id, log) = (actor.id, actor.cargo.unwrap());
    demolish(&mut run, SITE);
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&id].cargo, Some(log));
    assert_eq!(l.wares[&log].tree, Some(TARGET));
    assert_eq!(l.workers[&id].duty, Duty::Returning);
    assert!(l.works.claims.is_empty());
    continue_identically(&mut run, 2_000);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.workers[Job::Woodcutter as usize], 1);
    assert_eq!(l.depot.stock.wares[Log as usize], 1);
    balanced(&run);
}

#[test]
fn military_dismissal_keeps_rank_and_releases_land() {
    let (mut w, r) = flat();
    let mut stock = supplied(Barracks);
    stock.inventory.wares[Coin as usize] = 4;
    let mut run = single(&mut w, &r, stock, Barracks);
    enable_post_coins(&mut run);
    until(&mut run, |l| l.production_stats().promotions == 4);
    let expanded = Node { x: 27, y: 16 };
    assert_eq!(run.network().queries().owner(expanded), Some(0));
    demolish(&mut run, SITE);
    assert_eq!(run.network().queries().owner(expanded), None);
    assert_eq!(run.logistics().unwrap().depot.land(), 271);
    continue_identically(&mut run, 1_000);
    assert_eq!(
        run.logistics().unwrap().depot.stock.workers[Job::General as usize],
        1
    );
    balanced(&run);
}

#[test]
fn store_evacuation_includes_actual_stock_and_every_resident() {
    let (mut w, r) = flat();
    let mut stock = supplied(Storehouse);
    stock.inventory.workers[Job::Builder as usize] = 1;
    let mut run = single(&mut w, &r, stock, Storehouse);
    until(&mut run, |l| {
        l.depot_at(SITE)
            .is_some_and(|d| d.stock.workers[Job::Builder as usize] == 1 && d.stock.helpers() > 1)
    });
    let home = run.logistics().unwrap().depot.flag;
    let change = Command::Manage(Manage::Storage(
        home,
        StockItem::Ware(Board),
        Policy::Export,
    ));
    assert_eq!(send(&mut run, change.clone()), Outcome::Campaign(Ok(())));
    until(&mut run, |l| l.depot_at(SITE).unwrap().stock.boards() > 0);
    let store = run.logistics().unwrap().depot_at(SITE).unwrap();
    let count = u64::from(store.stock.boards());
    let helpers = usize::from(store.stock.helpers());
    demolish(&mut run, SITE);
    let l = run.logistics().unwrap();
    assert_eq!(l.demolition_losses()[Board as usize], count);
    assert_eq!(l.depots().count(), 1);
    assert!(
        l.workers()
            .filter(|w| w.job == Job::Helper && !w.porter())
            .count()
            >= helpers
    );
    assert_eq!(l.depot.stock.workers[Job::Builder as usize], 0);
    continue_identically(&mut run, 2_500);
    // The HQ still exports boards. The demolished depot's outstanding
    // delivery may enter the HQ only once we reopen it to that item.
    let l = run.logistics().unwrap();
    assert!(l
        .wares()
        .any(|(_, v)| v.material == Board && v.target == FlagId::UNASSIGNED));
    assert_eq!(send(&mut run, change), Outcome::Campaign(Ok(())));
    continue_identically(&mut run, 1_000);
    balanced(&run);
    let l = run.logistics().unwrap();
    let active = l
        .workers()
        .filter(|w| !w.porter() && w.job == Job::Helper)
        .count() as u64;
    assert_eq!(
        u64::from(l.depot.stock.helpers()) + active,
        12 + l.counts.arrivals
    );
}

#[test]
fn lost_road_returns_its_idle_or_loaded_carrier_with_no_rebuild() {
    for loaded in [false, true] {
        let (mut w, r) = flat();
        let mut run = start(&mut w, &r, 3, 1);
        let road = east(&mut run);
        let cargo = loaded.then(|| request(&mut run));
        until(&mut run, |l| {
            l.workers().any(|w| {
                w.duty == Duty::Serve(road)
                    && w.node.x == 18
                    && w.motion.is_none()
                    && w.cargo == cargo
            })
        });
        let by = run.logistics().unwrap().staff[&road].unwrap();
        edit(&mut run, Edit::RemoveRoad(road));
        assert!(run.logistics().unwrap().workers.contains_key(&by));
        continue_identically(&mut run, 600);
        let l = run.logistics().unwrap();
        assert_eq!(l.counts.returned, 1);
        assert_eq!(l.workers().count(), 0);
        check(&run, 3, 1);
        if let Some(id) = cargo {
            assert!(matches!(l.wares[&id].location,Location::Flag{flag,..} if flag==l.depot.flag));
            assert_eq!(l.counts.delivered, 0);
            east(&mut run);
            continue_identically(&mut run, 300);
            assert!(run.logistics().unwrap().wares[&id].delivered.is_some());
        }
    }
}

#[test]
fn severed_approach_releases_vacancy_and_specialist_recovers() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Mill), Mill);
    until(&mut run, |l| {
        l.workers().any(|w| w.job == Job::Builder && w.node.x == 18)
    });
    let f = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    let road = run.network().flag(f).unwrap().exits[West as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    assert!(run.logistics().unwrap().works.vacant.contains(&f));
    continue_identically(&mut run, 400);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.workers[Job::Builder as usize], 1);
    link(&mut run, GATE, 6);
    until(&mut run, |l| l.building(f).unwrap().staffed());
    demolish(&mut run, SITE);
    continue_identically(&mut run, 1_000);
    balanced(&run);
    assert_eq!(
        run.logistics().unwrap().depot.stock.workers[Job::Miller as usize],
        1
    );
}

#[test]
fn cancellation_releases_a_reservation_without_an_extra_copy() {
    let (mut w, r) = flat();
    let (mut net, mut l) = Logistics::found(&mut w, &r, START, supplied(Mill)).unwrap();
    let f = l.found_site(&mut net, 0, SITE, Mill).unwrap();
    let id = l.reserve(Board, f, true, 0);
    l.works.buildings.get_mut(&f).unwrap().inbound[BOARD] += 1;
    l.works.index(f);
    assert_eq!(l.available(Board), 11);
    assert!(l.demolish(&mut net, 0, SITE));
    assert_eq!(l.available(Board), 12);
    assert_eq!(l.depot.stock.boards(), 12);
    assert!(!l.wares.contains_key(&id));
    assert!(l.requests.is_empty());
    assert_eq!(l.demolition_losses()[BOARD], 0);
    l.validate(&net, 0).unwrap();
}

#[test]
fn worker_waits_for_a_permitted_depot_then_walks_back() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 3, 0);
    let road = east(&mut run);
    until(&mut run, |l| {
        l.workers()
            .any(|w| w.duty == Duty::Serve(road) && w.node.x == 18)
    });
    let home = run.logistics().unwrap().depot.flag;
    let policy = Command::Manage(Manage::Storage(
        home,
        StockItem::Worker(Job::Helper),
        Policy::Stop,
    ));
    assert_eq!(send(&mut run, policy.clone()), Outcome::Campaign(Ok(())));
    edit(&mut run, Edit::RemoveRoad(road));
    continue_identically(&mut run, 275);
    let l = run.logistics().unwrap();
    assert_eq!(l.counts.returned, 0);
    assert!(l.workers().any(|w| w.waiting == Some(Wait::Disconnected)));
    assert_eq!(send(&mut run, policy), Outcome::Campaign(Ok(())));
    continue_identically(&mut run, 160);
    assert_eq!(run.logistics().unwrap().counts.returned, 1);
    check(&run, 3, 0);
}

#[test]
fn outgoing_porter_survives_the_destruction_of_its_source() {
    let (mut w, r) = flat();
    let mut stock = supplied(Storehouse);
    stock.inventory.workers[Job::Builder as usize] = 1;
    let mut run = single(&mut w, &r, stock, Storehouse);
    until(&mut run, |l| l.depot_at(SITE).is_some());
    let home = run.logistics().unwrap().depot.flag;
    let local = run.logistics().unwrap().depot_at(SITE).unwrap().flag;
    let export = |f| Command::Manage(Manage::Storage(f, StockItem::Ware(Board), Policy::Export));
    assert_eq!(send(&mut run, export(home)), Outcome::Campaign(Ok(())));
    until(&mut run, |l| l.depot_at(SITE).unwrap().stock.boards() > 0);
    assert_eq!(send(&mut run, export(home)), Outcome::Campaign(Ok(())));
    until(&mut run, |l| l.wares().count() == 0);
    assert_eq!(send(&mut run, export(local)), Outcome::Campaign(Ok(())));
    until(&mut run, |l| {
        l.workers()
            .any(|w| w.porter() && w.home == local && w.cargo.is_some())
    });
    let actor = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| w.porter() && w.home == local && w.cargo.is_some())
        .unwrap();
    let (by, load) = (actor.id, actor.cargo.unwrap());
    demolish(&mut run, SITE);
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&by].duty, Duty::EvacuatingPorter);
    assert_eq!(l.wares[&load].location, Location::Carried(by));
    assert_eq!(l.wares[&load].target, home);
    continue_identically(&mut run, 2_000);
    balanced(&run);
}

#[test]
fn distant_rescue_uses_multiple_walks_and_no_position_jump() {
    let mut w = World::new(192, 32).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let (net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
    let remote = Node { x: 100, y: 17 };
    assert!(forestry::trail(&net, remote, GATE).is_none());
    l.recover_field(&net, remote, Job::Builder, West);
    let mut run = Replay::prepared(net, l, 123);
    run.step();
    let actor = run.logistics().unwrap().workers().next().unwrap();
    assert_eq!(actor.motion.unwrap().from, remote);
    assert_eq!(actor.path.len(), forestry::MAX_WALK - 1);
    continue_identically(&mut run, 1_600);
    let l = run.logistics().unwrap();
    assert_eq!(l.depot.stock.workers[Job::Builder as usize], 1);
    assert!(l.workers().next().is_none());
}

#[test]
fn free_play_occupation_sends_withdraws_and_saves_reinforcements() {
    let (mut w, r) = flat();
    let mut stock = supplied(Barracks);
    stock.inventory.workers[Job::Private as usize] = 3;
    let mut run = single(&mut w, &r, stock, Barracks);
    for _ in 0..9 {
        assert_eq!(
            send(&mut run, Command::Manage(Manage::Military(4, true))),
            Outcome::Campaign(Ok(()))
        );
    }
    let world = run.world();
    until(&mut run, |l| l.local_posts.arrivals(world).next().is_some());
    continue_identically(&mut run, 400);
    let extra = usize::from(Barracks.garrison()) - 1;
    assert_eq!(run.logistics().unwrap().local_ranks(SITE).len(), extra);
    assert_eq!(
        send(&mut run, Command::Manage(Manage::ResetMilitary)),
        Outcome::Campaign(Ok(()))
    );
    continue_identically(&mut run, 1000);
    assert!(run.logistics().unwrap().local_ranks(SITE).is_empty());
    assert_eq!(run.logistics().unwrap().depot.stock.workers[22], 2);
    demolish(&mut run, SITE);
    continue_identically(&mut run, 1000);
    assert_eq!(run.logistics().unwrap().depot.stock.workers[22], 3);
}

#[test]
fn completed_sites_burn_then_hold_ashes_until_the_ninth_row_visit() {
    use crate::world::Size;
    for kind in [Barracks, Storehouse, Fortress] {
        let (mut w, rules) = flat();
        let mut run = single(&mut w, &rules, supplied(kind), kind);
        until(&mut run, |l| {
            l.building_at(SITE).unwrap().stage == Stage::Ready
        });
        // Exercise both the same-tick visit and the longest initial delay.
        let delay = if kind == Barracks { 0 } else { 1 };
        while run.simulation().ticks() % 256 != SITE.y as u64 + delay {
            run.step();
        }
        let gate = demolish(&mut run, SITE);
        let tag = if kind == Barracks { 0 } else { 0x100 };
        let first = run.simulation().ticks() + if delay == 0 { 0 } else { 255 };
        let ash = first + 5 * 256;
        let clear = ash + 3 * 256;
        let mut twin = resume_copy(&run);
        while run.simulation().ticks() < clear {
            let t = run.simulation().ticks();
            let q = run.network().queries();
            let word = if t < ash {
                0xdc00 | tag | ((ash - 1 - t) / 256) as u16
            } else {
                0xe000 | tag | ((clear - 1 - t) / 256) as u16
            };
            assert_eq!(q.object(SITE), word, "{kind:?} tick {t}");
            let site = q.site(SITE);
            assert_eq!(site.size, Size::None);
            assert!(!site.can_flag && !site.can_grow && site.road_blocked);
            assert_eq!(site.can_pass, t >= ash);
            assert!(crate::render::Aid::at(run.network(), SITE).is_none());
            assert!(run.network().flag(gate).unwrap().exits[West as usize].is_some());
            if t == ash || t == ash - 1 || t == clear - 1 {
                assert_eq!(run.checkpoint(), twin.checkpoint());
                twin = resume_copy(&run);
            }
            if t == first || t == ash {
                let cmd = Command::Found {
                    player: 0,
                    at: SITE,
                    kind,
                };
                let result = send(&mut run, cmd.clone());
                assert!(matches!(result, Outcome::Found(Err(_))));
                assert_eq!(send(&mut twin, cmd), result);
            } else {
                assert_eq!(run.step(), twin.step());
            }
        }
        assert_eq!(run.checkpoint(), twin.checkpoint());
        assert_eq!(run.network().queries().object(SITE), 0);
        assert!(crate::render::Aid::at(run.network(), SITE).is_some());
        assert_eq!(build(&mut run, SITE, kind), gate);
    }
}

#[test]
fn reject_orphaned_or_impossible_destruction_stages() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Barracks), Barracks);
    until(&mut run, |l| {
        l.building_at(SITE).unwrap().stage == Stage::Ready
    });
    demolish(&mut run, SITE);
    let mut l = run.logistics().unwrap().clone();
    let tick = l.tick();
    let mut net = Network {
        base: run.network().base,
        state: run.network().state.clone(),
    };
    for word in [0xdc06, 0xde00, 0xe003, 0xe200] {
        net.set_object(SITE, word);
        assert!(l.validate(&net, tick).is_err());
    }
    let queue = l
        .works
        .decaying
        .get_mut(&Logistics::next_visit(SITE, tick))
        .unwrap();
    queue.push(SITE);
    assert!(l.validate(run.network(), tick).is_err());
    l.works.decaying.clear();
    assert!(l.validate(run.network(), tick).is_err());
}

#[test]
fn all_garrisons_suspend_new_coin_requests_and_restore_the_switch() {
    for kind in [Barracks, Guardhouse, Watchtower, Fortress] {
        let (mut w, r) = flat();
        let mut stock = supplied(kind);
        stock.inventory.wares[Coin as usize] = 2;
        let mut run = single(&mut w, &r, stock, kind);
        run = resume_copy(&run);
        until(&mut run, |l| l.building_at(SITE).unwrap().staffed());
        advance(&mut run, 960);
        run = resume_copy(&run);
        let l = run.logistics().unwrap();
        let f = l.building_at(SITE).unwrap().flag;
        assert!(!l.management().coins(f));
        assert_eq!(l.available(Coin), 2);
        assert_eq!(l.building(f).unwrap().inbound[Coin as usize], 0);
        assert_eq!(l.production_stats().promotions, 0);
        for enabled in [true, false] {
            assert_eq!(
                send(&mut run, Command::Manage(Manage::Coins(f, enabled))),
                Outcome::Campaign(Ok(()))
            );
            let copy = resume_copy(&run);
            assert_eq!(copy.checkpoint(), run.checkpoint());
            let mut l = copy.logistics().unwrap().clone();
            assert_eq!(l.management().coins(f), enabled);
            l.request_nonindustrial(copy.network());
            assert_eq!(
                l.requests
                    .iter()
                    .any(|id| l.wares[id].target == f && l.wares[id].material == Coin),
                enabled
            );
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn map_stop_sign_matches_the_installed_sprite_and_national_anchor() {
    use crate::{
        assets::{FlagSprites, Graphics, Workers},
        render::{Camera, Renderer, Resolution},
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let size = Resolution::ALL[3];
    let (cx, cy) = size.center();
    for kind in [Barracks, Guardhouse, Watchtower, Fortress, Woodcutter] {
        let (mut w, r) = flat();
        let mut on = single(&mut w, &r, supplied(kind), kind);
        until(&mut on, |l| l.building_at(SITE).unwrap().staffed());
        let f = on.logistics().unwrap().building_at(SITE).unwrap().flag;
        let mut off = resume_copy(&on);
        let change = |enabled| {
            Command::Manage(if kind == Woodcutter {
                Manage::Production(f, enabled)
            } else {
                Manage::Coins(f, enabled)
            })
        };
        assert_eq!(send(&mut off, change(false)), Outcome::Campaign(Ok(())));
        assert_eq!(send(&mut on, change(true)), Outcome::Campaign(Ok(())));
        let camera = Camera::at_site(on.world(), on.network(), SITE);
        let mut renderer = Renderer::with_resolution(on.world(), &gfx, size);
        let mut scene = |r: &Replay| {
            renderer
                .draw_settlement(camera, 0, r, &flags, &art)
                .to_vec()
        };
        let mut expected = scene(&on);
        let stopped = scene(&off);
        assert!(stopped != expected, "missing {kind:?} sign");
        let (x, y) = art.sites[0][kind as usize].sign;
        for span in &gfx.shape(46).unwrap().spans {
            let at = (cy + y + span.y) as usize * size.size().0 + (cx + x + span.x) as usize;
            for (p, &color) in expected[at..].iter_mut().zip(&span.pixels) {
                *p = gfx.palette[usize::from(color)];
            }
        }
        let mismatches = stopped
            .iter()
            .zip(&expected)
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(mismatches, 0, "{kind:?} ({x},{y})");
        assert!(scene(&resume_copy(&off)) == stopped);
        assert_eq!(send(&mut off, change(true)), Outcome::Campaign(Ok(())));
        on.step();
        assert!(scene(&on) == scene(&off));
        assert!(scene(&on) == scene(&resume_copy(&off)));
    }
}

#[test]
fn outdoor_trails_match_fifo_even_at_closed_endpoints_and_seams() {
    // Keep an independent comparison with the full multi-target traversal,
    // including the exact sequence of directions on equal-length walks.
    let world = World::new(13, 10).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut net = Network::new(&world, &rules);
    let nodes: Vec<_> = (0..world.height())
        .flat_map(|y| (0..world.width()).map(move |x| Node { x, y }))
        .collect();
    for &n in &nodes {
        if (n.x * 23 + n.y * 11 + n.x * n.y) % 7 < 2 {
            net.set_object(n, 0xcc00);
        }
    }
    let isolated = Node { x: 0, y: 0 };
    for d in Direction::ALL {
        net.set_object(world.neighbour(isolated, d), 0xcc00);
    }
    for &from in nodes.iter().step_by(7) {
        for &to in &nodes {
            let expected = forestry::trail_to(&net, from, Some(forestry::MAX_WALK), |n| {
                (n == to).then_some(())
            })
            .map(|(_, p)| p);
            assert_eq!(
                forestry::trail(&net, from, to),
                expected,
                "{from:?} to {to:?}"
            );
        }
    }
    assert!(forestry::trail(&net, Node { x: 5, y: 5 }, isolated).is_none());
    let adjacent = world.neighbour(isolated, West);
    assert_eq!(forestry::trail(&net, adjacent, isolated).unwrap(), [East]);
    net.set_object(adjacent, 0);
    assert!(forestry::trail(&net, world.neighbour(adjacent, West), isolated).is_some());
}

#[test]
fn outdoor_walk_regions_reject_only_disconnected_approaches() {
    // Two coasts with identical WLD continent bytes. Either endpoint may
    // be in deep water. Neither the target nor the start must be passable.
    let mut world = World::new(18, 8).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Water;
    for side in [Layer::Lower, Layer::Right] {
        for (i, face) in world.plane_mut(side).iter_mut().enumerate() {
            *face = u8::from(i % 9 >= 2);
        }
    }
    world.prepare_walk_regions(&rules);
    let from = Node { x: 0, y: 0 };
    let shore = Node { x: 9, y: 0 };
    let mut net = Network::new(&world, &rules);
    assert!(net.queries().can_pass(shore));
    assert!(!net.queries().can_approach(from, shore));
    let fish = world.neighbour(shore, West);
    assert!(!net.queries().can_pass(fish));
    assert!(forestry::trail(&net, from, fish).is_none());
    assert_eq!(forestry::trail(&net, fish, shore).unwrap(), [East]);
    let seam = world.neighbour(from, West);
    assert_eq!(forestry::trail(&net, from, seam).unwrap(), [West]);
    net.set_object(Node { x: 1, y: 2 }, 0xcc00);
    for y in 0..2 {
        for x in 0..world.width() {
            let start = Node { x, y };
            for y in 0..world.height() {
                for x in 0..world.width() {
                    let end = Node { x, y };
                    let expected = forestry::trail_to(&net, start, Some(forestry::MAX_WALK), |n| {
                        (n == end).then_some(())
                    })
                    .map(|(_, p)| p);
                    assert_eq!(
                        forestry::trail(&net, start, end),
                        expected,
                        "{start:?} to {end:?}"
                    );
                }
            }
        }
    }
    // Reinterpreting or editing the terrain must never reuse stale labels.
    let dry = WorldRules::uniform_fixture(Ground::Meadow);
    assert!(forestry::trail(&Network::new(&world, &dry), from, fish).is_some());
    world.plane_mut(Layer::Lower).fill(0);
    assert!(forestry::trail(&Network::new(&world, &rules), from, fish).is_some());
}

#[test]
fn outdoor_selection_keeps_the_chosen_resource_even_across_water() {
    // All continent bytes agree. Split both sides of the torus, leaving a
    // desirable target inside the normal search ring but on the other coast.
    use crate::sim::GameplayRng;
    for kind in [Woodcutter, Quarry, Fishery, Hunter, Farm, Forester] {
        let (mut world, mut rules) = flat();
        rules.grounds[1] = Ground::Water;
        for plane in [Layer::Right, Layer::Lower] {
            for (i, t) in world.plane_mut(plane).iter_mut().enumerate() {
                *t = u8::from(matches!(i%32, 1..=5 | 24..=27));
            }
        }
        let far = Node { x: 28, y: 16 };
        match kind {
            Woodcutter => set(&mut world, far, 0xc430),
            Quarry => set(&mut world, far, 0xcc04),
            Fishery => {
                for x in 26..=27 {
                    world.plane_mut(Layer::Resources)[16 * 32 + x] = 0x87;
                }
            }
            _ => {}
        }
        let mut run = single(&mut world, &rules, supplied(kind), kind);
        until(&mut run, |l| {
            l.building_at(SITE).is_some_and(|b| b.staffed() && b.home)
        });
        let net = run.network();
        let mut l = run.logistics().unwrap().clone();
        let b = l.building_at(SITE).unwrap();
        let (f, worker) = (b.flag, b.assigned.unwrap());
        let no_field = matches!(kind, Farm | Forester);
        if no_field {
            l.works
                .claims
                .extend(fields::nearby(net.base.world, SITE, 6));
        } else if kind == Hunter {
            // Freeze wildlife for these independent selection calls.
            l.works.animals.clear();
            let mut probe = GameplayRng::new(73);
            for ducks in [0, 1, 21, 22] {
                l.works.animals.insert(far, vec![6; ducks]);
                l.start_outside(net, f, worker, &mut probe);
                assert_eq!(l.building(f).unwrap().blocked, Some(Blocker::NoGame));
            }
            assert_eq!(probe.draw(), GameplayRng::new(73).draw());
            // A huntable animal beyond the cheap probe still participates.
            l.works.animals.get_mut(&far).unwrap().push(1);
        }
        let mut rng = GameplayRng::new(73);
        let mut expected = GameplayRng::new(73);
        for _ in 0..8 {
            if kind == Woodcutter {
                l.start_chop(net, f, worker, &mut rng);
            } else {
                l.start_outside(net, f, worker, &mut rng);
            }
            if !no_field {
                expected.draw();
            }
            assert_eq!(
                l.building(f).unwrap().blocked,
                Some(if no_field {
                    Blocker::NoField
                } else {
                    Blocker::NoPath
                }),
                "{kind:?}"
            );
            assert!(l.workers[&worker].path.is_empty());
            assert!(l.building(f).unwrap().home);
        }
        assert_eq!(rng.draw(), expected.draw(), "{kind:?}");
    }
}

#[test]
fn growth_and_passage_match_the_full_site_through_live_edits() {
    let (mut w, mut r) = flat();
    r.grounds[1] = Ground::Water;
    r.grounds[2] = Ground::Mountain1;
    for side in [Layer::Lower, Layer::Right] {
        for (i, t) in w.plane_mut(side).iter_mut().enumerate() {
            *t = match i % 32 {
                3..=10 => 1,
                18..=20 => 2,
                _ => 0,
            };
        }
    }
    w.prepare_walk_regions(&r);
    let mut net = Network::new(&w, &r);
    let check = |net: &Network| {
        let q = net.queries();
        for y in -1..=w.height() {
            for x in -1..=w.width() {
                let n = Node { x, y };
                let full = q.site(n);
                assert_eq!(
                    (q.can_pass(n), q.can_grow(n)),
                    (full.can_pass, full.can_grow),
                    "{n:?}"
                );
            }
        }
    };
    check(&net);
    for y in 0..w.height() {
        for x in 0..w.width() {
            if (x + y) % 3 == 0 {
                net.set_object(
                    Node { x, y },
                    [0x4000, 0xcc01, 0xdc00, 0xc430, 0xe000, 0xd003][(x + 2 * y) as usize % 6],
                );
            }
        }
    }
    check(&net);
    for y in 0..w.height() {
        for x in 0..w.width() {
            net.set_object(Node { x, y }, 0);
        }
    }
    check(&net);
}

#[test]
fn simultaneous_disconnected_trails_leave_no_marks_for_later_walkers() {
    let mut w = World::new(128, 128).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Water;
    for side in [Layer::Lower, Layer::Right] {
        for (i, t) in w.plane_mut(side).iter_mut().enumerate() {
            *t = u8::from(i % 16 >= 8);
        }
    }
    w.prepare_walk_regions(&rules);
    let net = Network::new(&w, &rules);
    for i in 0..10_000 {
        let n = Node {
            x: (i / 128 % 8) * 16 + 6,
            y: i % 128,
        };
        let goal = w.wrap(Node {
            x: n.x + 10,
            y: n.y,
        });
        assert!(forestry::trail(&net, n, goal).is_none());
        assert_eq!(
            forestry::trail(&net, n, w.neighbour(n, East)).unwrap(),
            [East]
        );
    }
}
