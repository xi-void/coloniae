use super::*;

#[test]
fn empty_water_and_road_interiors_keep_inert_stones_across_restore() {
    synthetic(|net, l, c| {
        let water = Node { x: 14, y: 4 };
        assert!(!net.queries().terrain(water).any_walk());
        let before_road = Node { x: 13, y: 15 };
        let on_road = Node { x: 14, y: 15 };
        let deposit = Node { x: 25, y: 30 };
        let opening = Overview::count(l, l, Some(c));
        assert!(!c.siege_impact(net, l, 1, before_road));
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..4 {
            l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
        }
        l.edit(net, 0, Edit::Finish).unwrap();
        c.sync_occupancy(net, l);
        for at in [before_road, on_road] {
            assert!(net.queries().has_road(at));
        }
        assert_eq!(net.queries().object(before_road), SMALL_STONES);
        let edges = net.state.edges.clone();
        let sites = [before_road, on_road, water, deposit];
        for at in sites {
            let resource = net.queries().resource(at);
            assert!(!c.siege_impact(net, l, 1, at));
            assert_eq!(net.queries().object(at), SMALL_STONES);
            assert_eq!(net.queries().resource(at), resource);
            assert_eq!(c.rivals[0].topology.objects[&at], SMALL_STONES);
        }
        assert_eq!(net.state.edges, edges);
        assert_eq!(Overview::count(l, l, Some(c)), opening);
        let run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 42)
            .with_test_campaign(c.clone());
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(run.checkpoint() == restored.checkpoint());
        for _ in 0..4096 {
            restored.step();
        }
        for at in sites {
            assert_eq!(restored.network().queries().object(at), SMALL_STONES);
        }
        assert_eq!(restored.network().queries().resource(deposit), 0x42);
        assert_eq!(restored.logistics().unwrap().production_stats().quarried, 0);
        assert_eq!(
            restored.logistics().unwrap().depot.stock.wares()[Material::Stone as usize],
            0
        );
    })
}

#[test]
fn occupied_objects_are_never_overwritten_and_new_growth_replaces_debris() {
    synthetic(|net, l, c| {
        for obj in [0xc431, 0xc802, 0xcc05, 0xd000, 0xdc05, 0xe002] {
            net.set_object(HOME, obj);
            c.rivals[0].topology.objects.insert(OTHER, obj);
            for at in [HOME, OTHER] {
                assert!(!c.siege_impact(net, l, 1, at));
            }
            assert_eq!(net.queries().object(HOME), obj);
            assert_eq!(c.rivals[0].topology.objects[&OTHER], obj);
        }
        net.set_object(HOME, 0);
        c.rivals[0].topology.objects.insert(OTHER, 0);
        for at in [HOME, OTHER] {
            assert!(!c.siege_impact(net, l, 1, at));
            assert_eq!(net.queries().object(at), SMALL_STONES);
            assert!(net.queries().site(at).can_grow);
        }
        net.set_object(HOME, 0xc431);
        c.rivals[0].on_map(net, |v, _, _| v.set_object(OTHER, 0xd000));
        c.sync_occupancy(net, l);
        assert_eq!(net.queries().object(HOME), 0xc431);
        assert!(!c.rivals[0].topology.objects.contains_key(&HOME));
        assert_eq!(net.queries().object(OTHER), 0xd000);
        assert!(net.queries().site(OTHER).road_blocked);
        assert_eq!(c.rivals[0].topology.objects[&OTHER], 0xd000);
    })
}

#[test]
fn building_and_gate_replace_both_copies_even_after_the_flag_is_removed() {
    synthetic(|net, l, c| {
        for at in [HOME, OTHER] {
            let gate = net.base.world.neighbour(at, Direction::SouthEast);
            for n in [at, gate] {
                assert!(!c.siege_impact(net, l, 0, n));
                assert_eq!(net.queries().object(n), SMALL_STONES);
            }
            let build = |view: &mut Network, side: &mut Logistics| {
                side.found_site(view, side.depot.owner, at, BuildingKind::Woodcutter)
                    .unwrap()
            };
            let f = if at == HOME {
                build(net, l)
            } else {
                c.rivals[0].on_map(net, |v, e, _| build(v, e))
            };
            c.sync_occupancy(net, l);
            for n in [at, gate] {
                assert!(!c.siege_impact(net, l, 1, n));
                assert_ne!(net.queries().object(n), SMALL_STONES);
                assert_ne!(c.rivals[0].topology.objects.get(&n), Some(&SMALL_STONES));
            }
            let remove = |view: &mut Network, side: &mut Logistics| {
                assert!(side.demolish(view, side.depot.owner, at));
                side.edit(view, side.depot.owner, Edit::RemoveFlag(f))
                    .unwrap();
            };
            if at == HOME {
                remove(net, l)
            } else {
                c.rivals[0].on_map(net, |v, e, _| remove(v, e))
            }
            c.sync_occupancy(net, l);
            assert_eq!(net.queries().object(gate), 0);
            assert!(net.queries().flag(gate).is_none());
            assert_ne!(c.rivals[0].topology.objects.get(&gate), Some(&SMALL_STONES));
        }
    })
}

#[test]
fn migrated_survey_sign_still_occupies_the_landing_node() {
    synthetic(|net, l, c| {
        c.domain.signs.insert(HOME, 4);
        c.migrate_field(net, l).unwrap();
        assert!(c.domain.signs.is_empty());
        assert!(!c.siege_impact(net, l, 1, HOME));
        assert_eq!(l.signs_at(HOME), Some((4, 0)));
        assert_eq!(net.queries().object(HOME), 0);
        assert!(!c.rivals[0].topology.objects.contains_key(&HOME));
    })
}
