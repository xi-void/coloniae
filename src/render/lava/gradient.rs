//! All lengths are in the unprojected map plane until the last step.
//! A column is one unit. A row is sqrt(3)/2 units on the staggered grid.
use super::super::{HEIGHT_SCALE, STEP_X, STEP_Y};
use crate::world::{Direction, Node, World};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Current {
    pub angle: u8,
    // Quarter pixels travelled per 64 presentation frames.
    pub speed: u8,
}

#[derive(Clone, Copy)]
pub(crate) struct Slope {
    corners: [[f32; 2]; 3],
    face: [f32; 2],
}

impl Slope {
    pub fn new(w: &World, grades: &BTreeMap<Node, u8>, nodes: [Node; 3]) -> Self {
        let height = |p| {
            f32::from(
                grades
                    .get(&w.wrap(p))
                    .copied()
                    .unwrap_or_else(|| w.elevation(p)),
            )
        };
        // A least-squares tangent over all six neighbours, expressed as
        // height per column and per row. Sample wrapped heights but keep
        // the local offsets, including when a triangle straddles a seam.
        let corners = nodes.map(|n| {
            let [e, se, sw, w, nw, ne] = Direction::ALL.map(|d| height(n.adjacent(d)));
            [
                (2. * (e - w) + se - sw + ne - nw) / 6.,
                (se + sw - ne - nw) / 4.,
            ]
        });
        let [a, b, c] = nodes.map(height);
        let face = if nodes[0].y == nodes[1].y {
            [b - a, c - (a + b) * 0.5]
        } else {
            [b - c, (b + c) * 0.5 - a]
        };
        Self { corners, face }
    }

    pub fn current(self, p: i32, q: i32, r: i32, area: i32) -> Current {
        let [a, b, c] = self.corners;
        let inv = 1. / area as f32;
        // A smooth tangent across shared edges with a bias toward the
        // exact plane inside the face. Suppress uphill motion at a ridge.
        let weight = 1.5 * p.min(q).min(r) as f32 * inv;
        let grad = |i: usize| {
            let v = (a[i] * p as f32 + b[i] * q as f32 + c[i] * r as f32) * inv;
            v + (self.face[i] - v) * weight
        };
        let (mut x, mut y) = (-grad(0), -grad(1) * 4. / 3.);
        let [gx, gy] = self.face;
        let rise = gx * x + gy * y;
        let norm = gx * gx + gy * gy * 4. / 3.;
        // Leave a small downhill component when sliding along a ridge.
        // This also gives room for rounding the cached direction.
        let limit = -0.06 * (norm * (x * x + 0.75 * y * y)).sqrt();
        if rise > limit {
            let remove = (rise - limit) / norm;
            x -= gx * remove;
            y -= gy * remove * 4. / 3.;
        }
        // Projection also moves descending material toward the bottom
        // of the frame. Do not equate screen-down with downhill.
        let fall = -(gx * x + gy * y);
        let sy = (y * STEP_Y as f32 + fall * HEIGHT_SCALE as f32) / STEP_X as f32;
        let length = (x * x + sy * sy).sqrt();
        let speed = (104. * length / (length + 1.6)).round() as u8;
        if speed == 0 {
            return Current::default();
        }
        let current = Current {
            angle: (sy.atan2(x) * (128. / std::f32::consts::PI)).round() as i32 as u8,
            speed,
        };
        // Test the actual quantized pixel step against the projected
        // face. On a nearly edge-on slope rounding can reverse the sign.
        let (dx, dy) = current.velocity();
        let change = gx * (dx * STEP_Y) as f32 + gy * (dy * STEP_X) as f32;
        if change * (STEP_Y as f32 - gy * HEIGHT_SCALE as f32) > 0. {
            Current::default()
        } else {
            current
        }
    }
}

// One changed grade affects its incident faces and the six adjacent
// tangents. Invalidate the view only when the change can reach lava.
pub(crate) fn affected(
    w: &World,
    old: &BTreeMap<Node, u8>,
    new: Option<&BTreeMap<Node, u8>>,
) -> bool {
    let empty = BTreeMap::new();
    let new = new.unwrap_or(&empty);
    let touches = |n| {
        w.triangles(n)
            .into_iter()
            .any(crate::assets::visual::volcanic)
    };
    let near = |n| {
        touches(n)
            || Direction::ALL
                .into_iter()
                .any(|d| touches(w.neighbour(n, d)))
    };
    old.keys().chain(new.keys()).any(|&n| {
        old.get(&n) != new.get(&n)
            && (near(n) || Direction::ALL.into_iter().any(|d| near(w.neighbour(n, d))))
    })
}
