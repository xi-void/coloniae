//! Synthetic terrain pixels. No installation, campaign, palette or timers.
use crate::{
    assets::visual::{self, Lava, Origin},
    render::{
        ambient::{animate, Colors, Sample},
        lava::gradient::{affected, Current, Slope},
        Camera, Clip, Resolution, Surface, Zoom,
    },
    world::{Layer, Node, World},
};

const COLORS: Colors = Colors {
    coast: None,
    lava: Some(Lava {
        shadow: [32, 12, 16],
        basalt: [80, 30, 40],
        rim: [181, 72, 48],
        ember: [145, 28, 21],
        molten: [241, 49, 26],
        amber: [255, 162, 28],
        gold: [255, 251, 167],
        origin: Origin::Independent,
    }),
};
const BACKGROUND: u32 = 0xff532e41;

fn prepare(size: Resolution, zoom: Zoom, raw: u8, amount: u8, fringe: bool) -> Surface {
    prepare_current(
        size,
        zoom,
        raw,
        amount,
        fringe,
        Current {
            angle: 43,
            speed: 57,
        },
    )
}

fn prepare_current(
    size: Resolution,
    zoom: Zoom,
    raw: u8,
    amount: u8,
    fringe: bool,
    current: Current,
) -> Surface {
    let w = World::new(3, 4).unwrap();
    let cam = Camera::at(&w, Node::default())
        .with_resolution(size)
        .with_zoom(zoom);
    let mut terrain = Surface::world(size, Some(visual::shadow()));
    terrain.grid = cam.viewport().1;
    terrain.ink.fill(BACKGROUND);
    terrain.surf.resize(
        terrain.len(),
        Sample::Face {
            raw,
            amount,
            current,
            fringe,
        },
    );
    COLORS.prepare(&mut terrain, cam, Clip::full(size), &w, None);
    terrain
}

fn frame(terrain: &Surface, tick: u32) -> Vec<u32> {
    let mut dst = Surface::world(terrain.size, Some(terrain.shadow));
    dst.restore(terrain);
    animate(&mut dst, terrain, COLORS, tick);
    dst.ink
}

#[test]
fn lava_wraps_at_both_seams_and_the_full_time_period() {
    // Two copies on both axes with an odd number of staggered columns.
    let size = Resolution { w: 336, h: 224 };
    let terrain = prepare(size, Zoom::ORIGINAL, 0x10, 240, false);
    let pixels = frame(&terrain, 0);
    for y in 0..112usize {
        for x in 0..168 {
            let at = y * 336 + x;
            assert_eq!(pixels[at], pixels[at + 168]);
            assert_eq!(pixels[at], pixels[at + 336 * 112]);
        }
    }
    assert!(pixels == frame(&terrain, 512));
    assert!(pixels != frame(&terrain, 173));
    assert!(pixels != frame(&terrain, 256));
}

#[test]
fn lava_shares_native_samples_at_every_zoom_and_respects_the_fringe() {
    let size = Resolution { w: 96, h: 96 };
    let draw = |zoom: Zoom, fringe| {
        let terrain = prepare(size, zoom, 0x10, 240, fringe);
        let pixels = frame(&terrain, 212);
        let mut points = vec![];
        for y in (-20..=20).step_by(4) {
            for x in (-20..=20).step_by(4) {
                let idx = ((48 + zoom.scale(y)) * 96 + 48 + zoom.scale(x)) as usize;
                points.push(pixels[idx]);
            }
        }
        points
    };
    let full = draw(Zoom::ORIGINAL, false);
    let dark = draw(Zoom::ORIGINAL, true);
    assert!(full != dark);
    for z in Zoom::ALL {
        assert_eq!(draw(z, false), full);
        assert_eq!(draw(z, true), dark);
    }
}

#[test]
fn volcanic_roles_keep_separate_heat_and_unpainted_ground_stays_still() {
    let size = Resolution { w: 96, h: 80 };
    let faces: Vec<_> = (0..23).filter(|&raw| visual::volcanic(raw)).collect();
    assert_eq!(faces, [0x10, 0x14, 0x15, 0x16]);
    let mut images = vec![];
    for raw in faces {
        let terrain = prepare(size, Zoom::ORIGINAL, raw, 240, false);
        let hot = frame(&terrain, 47);
        assert!(hot != frame(&terrain, 106));
        assert!(!images.contains(&hot));
        images.push(hot);
    }
    let clear = prepare(size, Zoom::ORIGINAL, 0x11, 0, false);
    assert!(frame(&clear, 121).into_iter().all(|c| c == BACKGROUND));
}

fn faces(at: Node) -> [[Node; 3]; 2] {
    use crate::world::Direction::*;
    let se = at.adjacent(SouthEast);
    [
        [at, se, at.adjacent(SouthWest)],
        [at, at.adjacent(East), se],
    ]
}

#[test]
fn current_follows_the_plane_on_both_faces_across_wraps() {
    // Set a plane on the covering sheet, across both wrapped axes.
    let mut w = World::new(9, 8).unwrap();
    let mut velocity = |gx: i32, gy: i32| {
        for y in -4i32..4 {
            for x in -4i32..5 {
                let h = 60 + gx * (2 * x + (y & 1)) + gy * y;
                let n = w.wrap(Node { x, y });
                w.plane_mut(Layer::Height)[(n.y * 9 + n.x) as usize] = h as u8 | 0x80;
            }
        }
        let mut steps = Vec::new();
        for n in [Node { x: 8, y: 7 }, Node::default()] {
            for face in faces(n) {
                let slope = Slope::new(&w, &Default::default(), face);
                for [p, q, r] in [[1, 1, 1], [0, 2, 1], [3, 0, 0]] {
                    steps.push(slope.current(p, q, r, 3).velocity());
                }
            }
        }
        assert!(steps.iter().all(|v| *v == steps[0]));
        steps[0]
    };
    assert_eq!(velocity(0, 0), (0, 0));
    // The projected fall adds a downward component even on an E-W slope.
    let (x, y) = velocity(1, 0);
    assert!(x < 0 && y > 0);
    assert_eq!(velocity(-1, 0), (-x, y));
    let gentle = velocity(0, 1);
    let steep = velocity(0, 3);
    assert_eq!(gentle.0, 0);
    assert!(steep.1 < gentle.1 && gentle.1 < 0);
    assert!(velocity(0, -2).1 > 0);
}

#[test]
fn quantized_steps_do_not_climb_at_ridges_or_near_vertical_faces() {
    // Independent check in projected pixels using the two edge vectors,
    // including nearly foreshortened faces and opposing neighbours.
    let mut w = World::new(8, 8).unwrap();
    let at = Node { x: 3, y: 3 };
    for nodes in faces(at) {
        for dh1 in -6..=6 {
            for dh2 in -6..=6 {
                w.plane_mut(Layer::Height).fill(27);
                for (n, h) in nodes.into_iter().zip([16, 16 + dh1, 16 + dh2]) {
                    w.plane_mut(Layer::Height)[(n.y * 8 + n.x) as usize] = h as u8;
                }
                let s = Slope::new(&w, &Default::default(), nodes);
                let [a, b, c] = nodes.map(|n| crate::render::project(&w, n));
                let (u, v, i, j) = (b.0 - a.0, b.1 - a.1, c.0 - a.0, c.1 - a.1);
                for [p, q, r] in [[2, 2, 2], [5, 1, 0], [0, 3, 3], [0, 0, 6]] {
                    let (dx, dy) = s.current(p, q, r, 6).velocity();
                    let rise = (dh1 * j - dh2 * v) * dx + (dh2 * u - dh1 * i) * dy;
                    assert!(rise * (u * j - i * v).signum() <= 0);
                }
            }
        }
    }
}

#[test]
fn construction_grades_refresh_the_affected_tangents() {
    let mut w = World::new(10, 10).unwrap();
    let n = Node::default();
    let face = faces(n)[1];
    let near = Node { x: 2, y: 0 };
    w.plane_mut(Layer::Right)[0] = 0x10;
    let empty = std::collections::BTreeMap::new();
    let grades = std::collections::BTreeMap::from([(near, 4)]);
    let far = std::collections::BTreeMap::from([(Node { x: 5, y: 5 }, 4)]);
    assert!(!affected(&w, &empty, Some(&far)));
    assert!(affected(&w, &empty, Some(&grades)));
    assert!(affected(&w, &grades, None));
    assert!(!affected(&w, &grades, Some(&grades)));
    let step = |g| Slope::new(&w, g, face).current(0, 1, 0, 1).velocity();
    assert_eq!(step(&empty), (0, 0));
    assert!(step(&grades).0 < 0);
    assert_eq!(w.elevation(near), 0);
}

#[test]
fn molten_highlights_travel_with_the_current_in_both_directions() {
    // At this speed a highlight should move two native pixels in eight
    // frames. Compare both offsets on the final, warped and shaded image.
    let size = Resolution { w: 96, h: 80 };
    for (angle, shift) in [(0, 2), (64, 192), (128, -2), (192, -192)] {
        let terrain = prepare_current(
            size,
            Zoom::ORIGINAL,
            0x10,
            240,
            false,
            Current { angle, speed: 64 },
        );
        let (mut forward, mut reverse) = (0, 0);
        let green = |p: u32| ((p >> 8) & 255) as i32;
        for t in (0..512).step_by(32) {
            let from = frame(&terrain, t);
            let to = frame(&terrain, t + 8);
            for y in 2..78 {
                for x in 2..94 {
                    let i = y * 96 + x;
                    let delta =
                        |d: i32| (green(from[i as usize]) - green(to[(i + d) as usize])).abs();
                    forward += delta(shift);
                    reverse += delta(-shift);
                }
            }
        }
        assert!(forward < reverse, "angle {angle}: {forward} vs {reverse}");
    }
}

#[test]
fn magnified_melt_matches_individual_samples_across_damage_and_fringe() {
    // Use odd clip boundaries and shifted sampling grids. Two neighbours
    // can share coordinates but disagree on visibility or material.
    let world = World::new(7, 8).unwrap();
    let size = Resolution { w: 69, h: 51 };
    for zoom in [150, 200] {
        let mut cam = Camera::at(&world, Node::default())
            .with_resolution(size)
            .with_zoom(Zoom::try_from(zoom).unwrap());
        for shift in 0..3 {
            cam.pan_screen(&world, 1, -1);
            let fresh = || {
                let mut s = Surface::world(size, Some(visual::shadow()));
                s.grid = cam.viewport().1;
                let stride = s.stride();
                for i in 0..s.len() {
                    let (x, y) = (i % stride, i / stride);
                    s.ink[i] = BACKGROUND + i as u32;
                    s.surf.push(Sample::Face {
                        raw: if i % 17 == 0 { 0x14 } else { 0x10 },
                        fringe: i % 7 == 0,
                        amount: if i % 11 == 0 { 0 } else { 240 },
                        current: Current {
                            // Coherent patches exercise reuse on both axes.
                            angle: (x / 7 + 17 * (y / 5)) as u8,
                            speed: 57,
                        },
                    });
                }
                s
            };
            let mut reference = fresh();
            let mut actual = fresh();
            let paint =
                |surface: &mut Surface, rect| COLORS.prepare(surface, cam, rect, &world, None);
            for y in 0..size.h {
                for x in 0..size.w {
                    paint(
                        &mut reference,
                        Clip {
                            left: x,
                            top: y,
                            right: x + 1,
                            bottom: y + 1,
                        },
                    );
                }
            }
            // Disable neighbour reuse in the reference recolouring pass.
            reference.grid.zoom = Zoom::ORIGINAL;
            let full = Clip::full(size);
            paint(
                &mut actual,
                Clip {
                    left: 7,
                    top: 5,
                    right: 43,
                    bottom: 32,
                },
            );
            assert!(matches!(
                actual.surf[32 * size.w as usize + 33],
                Sample::Face { .. }
            ));
            assert!(matches!(
                actual.surf[12 * size.w as usize + 43],
                Sample::Face { .. }
            ));
            paint(&mut actual, full);
            assert!(reference.surf == actual.surf);
            assert!(reference.ink == actual.ink);
            // Require a complete 2x2 group as well as the clipped cases.
            let stride = actual.stride();
            assert!((0..actual.surf.len() - stride - 1).any(|i| {
                i % stride + 1 < stride
                    && matches!(actual.surf[i], Sample::Melt(_))
                    && [i + 1, i + stride, i + stride + 1]
                        .into_iter()
                        .all(|j| actual.surf[i] == actual.surf[j])
            }));
            for t in [0, 31, 63, 64, 127, 448, 511, 512] {
                assert!(
                    frame(&reference, t) == frame(&actual, t),
                    "{zoom}% pan {shift} frame {t}"
                );
            }
        }
    }
}
