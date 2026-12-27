use super::*;
use crate::render::{
    ambient::{animate, Colors, Sample},
    Camera, Clip, Surface,
};
use crate::world::Layer;

fn patch(width: u16, height: u16, face: u8) -> World {
    let mut w = World::new(width, height).unwrap();
    for layer in [Layer::Lower, Layer::Right] {
        w.plane_mut(layer).fill(face);
    }
    w
}

#[test]
fn isolated_faces_and_narrow_crossings_keep_their_centres() {
    // At the seam, one face of either orientation must remain recognizable
    // even at the high-water mark. The constructions are visual tests only.
    for layer in [Layer::Lower, Layer::Right] {
        for (outside, inside) in [(5, 7), (4, 5), (0, 6), (19, 0)] {
            let mut w = patch(9, 8, outside);
            w.plane_mut(layer)[0] = inside;
            let f = Field::new(&w, &BTreeMap::new(), None);
            let (x, y) = if layer == Layer::Lower {
                (28, 19)
            } else {
                (56, 9)
            };
            let d = f.distance(x, y, water(inside));
            assert_eq!(d > 0, water(inside));
            assert!(d.abs() > 6 * 16, "{d}");
            assert_eq!(f.distance(28, 56, water(outside)) > 0, water(outside));
        }
    }

    // One-row isthmus and its inverse, a single channel. Follow their
    // centre lines through both orientations all the way around the map.
    for (outside, inside) in [(5, 7), (7, 5)] {
        let mut w = patch(9, 8, outside);
        for layer in [Layer::Lower, Layer::Right] {
            w.plane_mut(layer)[..9].fill(inside);
        }
        let f = Field::new(&w, &BTreeMap::new(), None);
        for x in 0..w.width() * STEP_X {
            let d = f.distance(x, 14, water(inside));
            assert_eq!(d > 0, water(inside));
            assert!(d.abs() > 10 * 16);
        }
    }
}

#[test]
fn harbor_and_four_way_junction_stay_pinned() {
    let mut w = patch(8, 8, 7);
    w.plane_mut(Layer::Lower)[0] = 5;
    let normal = Field::new(&w, &BTreeMap::new(), None).distance(28, 0, true);
    w.plane_mut(Layer::Lower)[0] |= 64;
    let port = Field::new(&w, &BTreeMap::new(), None).distance(28, 0, true);
    assert!(normal < port && port.abs() <= 3 * 16, "{normal} {port}");
    w.plane_mut(Layer::Lower)[0] = 5;
    w.plane_mut(Layer::Right)[7 * 8 + 7] = 5;
    let mut legs = 0;
    corner(&w, &BTreeMap::new(), Node::default(), |a, b| {
        assert!([a, b].iter().any(|p| p.0 == 28. && p.1 == 0.));
        legs += 1;
    });
    assert_eq!(legs, 4);
}

#[test]
fn wrapped_curves_repeat_across_both_axes() {
    let mut w = patch(8, 8, 5);
    for layer in [Layer::Right, Layer::Lower] {
        for i in [0, 7, 56, 63] {
            w.plane_mut(layer)[i] = 7;
        }
    }
    let mut shifted = patch(8, 8, 5);
    for layer in [Layer::Right, Layer::Lower] {
        for i in [36, 35, 28, 27] {
            shifted.plane_mut(layer)[i] = 7;
        }
    }
    let a = Field::new(&w, &BTreeMap::new(), None);
    let b = Field::new(&shifted, &BTreeMap::new(), None);
    for x in -72i32..72 {
        for y in -48i32..48 {
            for sea in [false, true] {
                assert_eq!(
                    a.distance(x.rem_euclid(448), y.rem_euclid(224), sea),
                    b.distance(x + 224, y + 112, sea),
                    "{x} {y}"
                );
            }
        }
    }
}

#[test]
fn surf_is_locked_to_world_samples_at_every_zoom() {
    use crate::{
        assets::visual::Origin,
        render::{Resolution, Zoom},
    };
    // The north shore crosses both copies of this row. Compare a whole
    // transect through the surf at the same native pixels and timestamp.
    let mut w = patch(8, 8, 7);
    for layer in [Layer::Lower, Layer::Right] {
        w.plane_mut(layer)[..32].fill(5);
    }
    let field = Field::new(&w, &BTreeMap::new(), None);
    let colors = Coast {
        origin: Origin::Independent,
        sand: [246, 187, 115],
        stone: [133, 139, 112],
        ice: [183, 197, 225],
        shallows: [119, 218, 205],
        lagoon: [44, 188, 183],
        sea: [14, 147, 172],
        deep: [22, 98, 152],
        foam: [246, 239, 209],
    };
    let size = Resolution { w: 64, h: 128 };
    let draw = |zoom: Zoom, frame| {
        let c = Camera::at(&w, Node::default())
            .with_resolution(size)
            .with_zoom(zoom);
        let mut terrain = Surface::world(size, Some(crate::assets::visual::shadow()));
        terrain.surf.resize(terrain.len(), Sample::face(5, false));
        let clip = Clip::full(size);
        let colors = Colors {
            coast: Some(colors),
            lava: None,
        };
        colors.prepare(&mut terrain, c, clip, &w, Some(&field));
        let mut dst = Surface::world(size, Some(terrain.shadow));
        dst.restore(&terrain);
        animate(&mut dst, &terrain, colors, frame);
        let mut rgb = Vec::new();
        for y in (0..=28).step_by(4) {
            for x in (-12..=12).step_by(4) {
                let i = (64 + zoom.scale(y)) * 64 + 32 + zoom.scale(x);
                rgb.push(dst.ink[i as usize]);
            }
        }
        rgb
    };
    let initial = draw(Zoom::ORIGINAL, 0);
    let crest = draw(Zoom::ORIGINAL, 32);
    assert_ne!(initial, crest);
    for zoom in Zoom::ALL {
        assert_eq!(draw(zoom, 32), crest);
        assert_eq!(draw(zoom, 256), initial);
    }
}
