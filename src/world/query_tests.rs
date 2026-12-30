use super::*;
use std::collections::BTreeMap;
use Direction::*;
use Ground::*;

const ORIGIN: Node = Node { x: 0, y: 0 };

fn rules(kind: Ground) -> WorldRules {
    WorldRules {
        grounds: [kind; 23],
        decor_blocks: [false; 55],
        decor_removable: [false; 55],
    }
}

fn put(w: &mut World, layer: Layer, n: Node, value: u8) {
    let n = w.wrap(n);
    let at = (n.y * w.width() + n.x) as usize;
    w.plane_mut(layer)[at] = value;
}

fn object(w: &mut World, n: Node, value: u16) {
    let [lo, hi] = value.to_le_bytes();
    put(w, Layer::ObjectLow, n, lo);
    put(w, Layer::ObjectHigh, n, hi);
}

#[test]
fn wedges_have_the_same_two_faces_from_either_end() {
    let mut w = World::new(8, 6).unwrap();
    // Distinct test IDs around (0,0), including both seams.
    for (layer, x, y, value) in [
        (Layer::Lower, 0, 5, 1),
        (Layer::Right, 0, 0, 0xc2),
        (Layer::Lower, 0, 0, 0x43),
        (Layer::Right, 7, 0, 4),
        (Layer::Lower, 7, 5, 5),
        (Layer::Right, 7, 5, 6),
    ] {
        put(&mut w, layer, Node { x, y }, value);
    }
    assert_eq!(w.triangles(ORIGIN), [1, 2, 3, 4, 5, 6]);
    assert!(w.harbor(ORIGIN) && w.border(ORIGIN) && w.mountain_road(ORIGIN));
    for y in 0..6 {
        for x in 0..8 {
            let n = Node { x, y };
            for d in Direction::ALL {
                let t = w.triangles(n);
                let u = w.triangles(w.neighbour(n, d));
                let i = d as usize;
                let j = d.opposite() as usize;
                assert_eq!((t[i], t[(i + 1) % 6]), (u[(j + 1) % 6], u[j]));
            }
        }
    }
}

#[test]
fn movement_uses_incident_pairs_including_the_wrap_pair() {
    let t = Terrain([Water, Steppe, Mountain1, Snow, Lava, Water]);
    assert!(t.any_swim() && t.any_walk());
    assert_eq!(
        t.edge(NorthEast),
        Edge {
            walk: false,
            swim: true,
            joins_land: false
        }
    );
    assert_eq!(
        t.edge(East),
        Edge {
            walk: true,
            swim: false,
            joins_land: true
        }
    );
    assert_eq!(
        t.edge(West),
        Edge {
            walk: false,
            swim: false,
            joins_land: true
        }
    );
    assert!(!Terrain([Texture19; 6]).any_swim());
    assert!(Terrain([MountainMeadow; 6]).meadow());
    assert!(!Terrain([MountainMeadow; 6]).fertile());
    assert!(Terrain([Savannah, Steppe, Meadow, Meadow, Steppe, Savannah]).fertile());
    assert!(Terrain([Mountain1, Mountain2, Mountain2, Mountain1, Mountain2, Mountain1]).mountain());
}

#[test]
fn height_occupancy_border_and_site_flags_stay_distinct() {
    let mut w = World::new(8, 8).unwrap();
    let r = rules(Meadow);
    let site = |w: &World| Queries::new(w, &r).site(ORIGIN);
    put(&mut w, Layer::Height, ORIGIN, 0x80);
    put(&mut w, Layer::Sites, ORIGIN, 0x78);
    assert!(w.blocked(ORIGIN));
    assert_eq!(w.slope(ORIGIN), 0);
    assert_eq!(site(&w).encoded(), 4);
    assert!(!Queries::new(&w, &r).may_place(ORIGIN, 0, Size::Large));
    put(&mut w, Layer::Owner, ORIGIN, 0xf2);
    assert!(Queries::new(&w, &r).may_place(ORIGIN, 2, Size::Large));
    put(&mut w, Layer::Right, ORIGIN, 0x80);
    assert_eq!(site(&w).encoded(), 0x68);
    put(&mut w, Layer::Right, ORIGIN, 0);
    put(&mut w, Layer::Roads, ORIGIN, 1);
    assert_eq!(site(&w).encoded(), 0x49);
    put(&mut w, Layer::Sites, ORIGIN, 0x80);
    assert_eq!(site(&w).encoded(), 0xf8);
}

#[test]
fn obstacles_and_growth_are_local_and_independent() {
    let mut w = World::new(8, 8).unwrap();
    let mut r = rules(Meadow);
    r.decor_blocks[1] = true;
    let site = |w: &World| Queries::new(w, &r).site(ORIGIN);
    for (id, encoded) in [
        (0xc433, 0x68),
        (0xc800, 4),
        (0xc801, 0x78),
        (0xc8ff, 0x78),
        (0xcc01, 0x78),
        (0xd001, 0x78),
        (0xdc00, 0x78),
        (0x4001, 0x78),
        (0xe400, 0x78),
        (0xd800, 4),
        (0x8002, 4),
        (0, 4),
    ] {
        object(&mut w, ORIGIN, id);
        assert_eq!(site(&w).encoded(), encoded, "object {id:#x}");
    }
    let west = w.neighbour(ORIGIN, West);
    object(&mut w, west, 0xc400);
    assert_eq!(site(&w).size, Size::Small);
    assert!(site(&w).can_grow);
    object(&mut w, west, 0xcc01);
    assert_eq!(site(&w).encoded(), 9);
    object(&mut w, west, 0);
    let se = w.neighbour(ORIGIN, SouthEast);
    object(&mut w, se, 0xc400);
    assert_eq!(site(&w).size, Size::Flag);
}

#[test]
fn only_the_foresters_own_hut_allows_planting_on_its_three_rear_nodes() {
    let r = rules(Meadow);
    for hut in [ORIGIN, Node { x: 7, y: 1 }] {
        let mut w = World::new(8, 8).unwrap();
        object(&mut w, hut, 0x4000);
        for d in Direction::ALL {
            let n = w.neighbour(hut, d);
            let q = Queries::new(&w, &r);
            assert_eq!(
                q.can_plant_tree(n, hut),
                matches!(d, West | NorthWest | NorthEast)
            );
            assert!(!q.can_plant_tree(n, Node { x: 4, y: 4 }));
            assert!(!q.can_grow(n));
            assert!(!q.site(n).can_grow);
            assert_eq!(q.site(n).size, Size::Flag);
        }
        let rear = w.neighbour(hut, NorthWest);
        let other = w.neighbour(rear, NorthWest);
        for obstacle in [0x4000, 0xcc01, 0xd000, 0xdc00, 0xe000] {
            object(&mut w, other, obstacle);
            assert!(!Queries::new(&w, &r).can_plant_tree(rear, hut));
        }
        object(&mut w, other, 0);
        for (layer, value) in [
            (Layer::Roads, 1),
            (Layer::Sites, 0x80),
            (Layer::Right, 0x80),
        ] {
            put(&mut w, layer, rear, value);
            assert!(!Queries::new(&w, &r).can_plant_tree(rear, hut));
            put(&mut w, layer, rear, 0);
        }
        assert!(Queries::new(&w, &r).can_plant_tree(rear, hut));
    }
}

#[test]
fn slope_mine_entrance_and_outer_ring_limits() {
    let mut w = World::new(8, 8).unwrap();
    let se = w.neighbour(ORIGIN, SouthEast);
    let west = w.neighbour(ORIGIN, West);
    let outer = w.neighbour(west, NorthWest);
    let site = |w: &World, g| Queries::new(w, &rules(g)).site(ORIGIN);
    for (rise, house, mine) in [
        (1, Size::Large, Size::Mine),
        (2, Size::Flag, Size::Mine),
        (3, Size::Flag, Size::Mine),
        (4, Size::Flag, Size::Flag),
    ] {
        put(&mut w, Layer::Height, se, rise | 0x80);
        assert_eq!(site(&w, Meadow).size, house);
        let m = site(&w, Mountain1);
        assert_eq!(m.size, mine);
        assert!(!m.allows(Size::Small));
    }
    put(&mut w, Layer::Height, se, 0);
    for (rise, size) in [(4, Size::Flag), (3, Size::Large), (0, Size::Large)] {
        put(&mut w, Layer::Height, west, rise);
        assert_eq!(site(&w, Meadow).size, size);
    }
    put(&mut w, Layer::Height, outer, 2);
    assert_eq!(site(&w, Meadow).size, Size::Large);
    object(&mut w, outer, 0x4001);
    assert_eq!(site(&w, Meadow).size, Size::Medium);
    put(&mut w, Layer::Height, outer, 3);
    assert_eq!(site(&w, Meadow).size, Size::Small);
    put(&mut w, Layer::Height, outer, 0);
    object(&mut w, outer, 0);
    put(&mut w, Layer::Roads, west, 1);
    assert_eq!(site(&w, Meadow).size, Size::Medium);
    put(&mut w, Layer::Right, se, 128);
    assert_eq!(site(&w, Meadow).size, Size::Flag);
}

#[test]
fn site_exclusions_preserve_unusual_texture_semantics() {
    let mut w = World::new(8, 8).unwrap();
    for kind in [Snow, Swamp, Water, Lava, Texture19] {
        assert_eq!(Queries::new(&w, &rules(kind)).site(ORIGIN).encoded(), 0x78);
    }
    let mut r = rules(Water);
    r.grounds[1] = Swamp;
    put(&mut w, Layer::Right, ORIGIN, 1);
    assert_eq!(Queries::new(&w, &r).site(ORIGIN).encoded(), 0x78);
    let r = rules(Texture17);
    let q = Queries::new(&w, &r);
    assert!(!q.terrain(ORIGIN).any_walk());
    assert!(q.site(ORIGIN).can_flag);
}

#[test]
fn water_needs_both_faces_ownership_and_remaining_length() {
    let mut w = World::new(8, 8).unwrap();
    let mut r = rules(Water);
    r.grounds[1] = Meadow;
    let start = Node { x: 7, y: 7 };
    let d = SouthEast;
    let end = w.neighbour(start, d);
    assert_eq!(end, ORIGIN);
    let step = |w: &World, previous_steps| {
        Queries::new(w, &r).road_step(start, d, Road::Water { previous_steps }, 1)
    };
    assert!(!step(&w, 0));
    put(&mut w, Layer::Owner, end, 0xf1);
    assert!(step(&w, 3));
    assert!(!step(&w, 4));
    put(&mut w, Layer::Lower, start, 1);
    assert!(!step(&w, 0));
    put(&mut w, Layer::Lower, start, 0);
    put(&mut w, Layer::Roads, end, 1);
    assert!(!step(&w, 0));
    put(&mut w, Layer::Roads, end, 0);
    put(&mut w, Layer::Right, end, 128);
    assert!(!step(&w, 0));
    let flags = BTreeMap::from([(
        end,
        Flag {
            owner: 1,
            landing: true,
        },
    )]);
    let q = Queries::new(&w, &r).with_flags(&flags);
    let water = Road::Water { previous_steps: 3 };
    assert!(q.road_step(start, d, water, 1));
    assert!(!q.road_step(start, d, water, 2));
    assert!(!q.road_step(start, d, Road::Land, 1));
}

#[test]
fn land_step_checks_destination_and_endpoint_without_constructing_a_road() {
    let mut w = World::new(8, 8).unwrap();
    let mut r = rules(Meadow);
    r.grounds[1] = Water;
    let n = Node { x: 7, y: 7 };
    let to = w.neighbour(n, SouthEast);
    for landing in [false, true] {
        let flags = BTreeMap::from([(to, Flag { owner: 1, landing })]);
        let q = Queries::new(&w, &r).with_flags(&flags);
        assert!(!q.site(n).can_flag);
        assert_eq!(q.site(n).allows(Size::Large), !landing);
        assert!(q.road_step(n, SouthEast, Road::Land, 1));
        assert!(!q.road_step(n, SouthEast, Road::Land, 2));
    }
    put(&mut w, Layer::Lower, n, 1);
    put(&mut w, Layer::Right, n, 1);
    let q = Queries::new(&w, &r);
    assert!(q.terrain(n).edge(SouthEast).swim);
    assert!(q.road_step(n, SouthEast, Road::Land, 1));
    object(&mut w, to, 0xc400);
    assert!(!Queries::new(&w, &r).road_step(n, SouthEast, Road::Land, 1));
}
