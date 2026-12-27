//! German Gold mapview road quads. Corners are unwrapped screen vertices,
//! including endpoint elevation. Zero texels preserve the ground beneath.
use super::{triangle, Clip, Graphics, Vertex};
use crate::assets::Material;

/// Exact inputs to the indexed road and stone pass for one visible tile.
/// Camera, grading and exploration changes invalidate the whole layer.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Tile {
    pub byte: u8,
    pub mountain: bool,
    pub edges: u8,
    pub owner: Option<u8>,
}

pub(super) fn paint(
    dst: &mut super::Surface,
    gfx: &Graphics,
    corners: [Vertex; 4],
    byte: u8,
    mountain: bool,
) {
    let [a, e, se, sw] = corners;
    for field in 0..4 {
        let surface = (byte >> (field * 2)) & 3;
        if surface == 0 {
            continue;
        }
        let texture = if mountain { 11 } else { surface };
        if let Some(t) = &mut dst.trace {
            t.road(texture);
        }
        let vertices = match field {
            0 => [
                a.moved(-3, 3),
                a.moved(-3, -3),
                e.moved(3, -3),
                e.moved(3, 3),
            ],
            1 => [
                a.moved(-5, 0),
                a.moved(0, -5),
                se.moved(5, 0),
                se.moved(0, 5),
            ],
            2 => [
                a.moved(0, -5),
                a.moved(5, 0),
                sw.moved(0, 5),
                sw.moved(-5, 0),
            ],
            _ => [
                a.moved(-3, -3),
                a.moved(3, -3),
                a.moved(3, 3),
                a.moved(-3, 3),
            ],
        };
        let (left, right, height) = if field == 3 {
            (240, 254, 14)
        } else {
            (192, 239, 15)
        };
        let top = i32::from(texture - 1) * 16;
        let bottom = top + height;
        let uv = [[left, top], [left, bottom], [right, bottom], [right, top]]
            .map(|pair| pair.map(|v| (v << 8) + 127));
        for indices in [[0, 1, 2], [0, 2, 3]] {
            let material = Material {
                uv: indices.map(|i| uv[i]),
                flat: texture == 3,
            };
            triangle(
                dst,
                gfx,
                indices.map(|i| vertices[i]),
                material,
                true,
                Clip::full(dst.size),
            );
        }
    }
}
