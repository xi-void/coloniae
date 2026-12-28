//! German Gold mapview road quads. Corners are unwrapped screen vertices,
//! including endpoint elevation. Zero texels preserve the ground beneath.
use super::{triangle, Clip, Graphics, Vertex};
use crate::assets::{visual::construction::density, Material};

/// Exact inputs to the cached road and stone pass for one visible tile.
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
    let kit = gfx.pack.as_ref().and_then(|pack| pack.roads.as_ref());
    let d = density(dst.grid.zoom);

    for field in 0..4 {
        let surface = (byte >> (field * 2)) & 3;
        if surface == 0 {
            continue;
        }
        let texture = if mountain { 11 } else { surface };
        if let Some(t) = &mut dst.trace {
            t.road(texture, d, field == 3);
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
        if let Some(kit) = kit {
            let clip = match field {
                1 => join_bounds(dst, a, se),
                2 => join_bounds(dst, a, sw),
                _ => Clip::full(dst.size),
            };
            rgba(dst, &kit.levels[d - 1], vertices, texture, field == 3, clip);
            continue;
        }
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

// The diagonal cap corners reach five native pixels beyond a node,
// while the patch only covers three. Clip that overhang without moving
// the vertices or rescaling the strip, even on a steep or wrapped edge.
fn join_bounds(dst: &super::Surface, a: Vertex, b: Vertex) -> Clip {
    let q = dst.grid.zoom.quarters();
    let bounds = |start: i32, end: i32, bias: i32, extent| {
        let lo = ((start.min(end) - 3) * q + 3).div_euclid(4) - bias;
        let hi = ((start.max(end) + 3) * q).div_euclid(4) - bias + 1;
        (lo.max(0), hi.min(extent))
    };
    let (left, right) = bounds(a.x, b.x, dst.grid.bias.0, dst.size.w);
    let (top, bottom) = bounds(a.y, b.y, dst.grid.bias.1, dst.size.h);
    Clip {
        left,
        top,
        right,
        bottom,
    }
}

fn rgba(
    dst: &mut super::Surface,
    atlas: &crate::assets::visual::Level,
    vertices: [Vertex; 4],
    texture: u8,
    junction: bool,
    clip: Clip,
) {
    let d = atlas.w as i32 / 64;
    let row = match texture {
        1..=3 => i32::from(texture) - 1,
        11 => 3,
        _ => unreachable!(),
    };
    let (left, width, height) = if junction { (48, 15, 15) } else { (0, 48, 16) };
    let top = row * 16 * d;
    let right = (left + width) * d - 1;
    let bottom = top + height * d - 1;
    let mut uv = [
        [left * d, top],
        [left * d, bottom],
        [right, bottom],
        [right, top],
    ]
    .map(|pair| pair.map(|v| (v << 8) + 127));
    if junction {
        // The node quad starts along the top, the strips along the
        // left. Keep the patch's courses aligned with an eastbound road.
        uv.swap(1, 3);
    }
    for indices in [[0, 1, 2], [0, 2, 3]] {
        let material = Material {
            uv: indices.map(|i| uv[i]),
            flat: texture == 3,
        };
        super::raster::road_triangle(
            dst,
            atlas,
            indices.map(|i| vertices[i]),
            material,
            indices[2] == 3,
            clip,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::visual::{over, Level},
        render::{Resolution, Surface, Zoom},
    };

    fn quad() -> [Vertex; 4] {
        [(0, 0), (0, 8), (8, 8), (8, 0)].map(|(x, y)| Vertex { x, y, light: 64 })
    }

    #[test]
    fn diagonal_ends_stop_at_the_junction_without_breaking_the_centerline() {
        let size = Resolution { w: 160, h: 128 };
        let mut dst = Surface::world(size, Some([0; 4]));
        let atlas = Level {
            w: 64,
            pixels: vec![0xff808080; 64 * 64],
            mask: vec![],
            anchor: [0; 2],
        };
        let a = Vertex {
            x: 36,
            y: 8,
            light: 64,
        };
        for zoom in Zoom::ALL {
            dst.grid.zoom = zoom;
            for dx in [-28, 28] {
                let b = a.moved(dx, 28);
                let side = 5 * dx.signum();
                let quad = [
                    a.moved(-side, 0),
                    a.moved(0, -5),
                    b.moved(side, 0),
                    b.moved(0, 5),
                ];
                let clip = join_bounds(&dst, a, b);
                dst.ink.fill(0);
                rgba(&mut dst, &atlas, quad, 2, false, clip);
                for (i, &color) in dst.ink.iter().enumerate() {
                    if color != 0 {
                        let x = i as i32 % size.w;
                        let y = i as i32 / size.w;
                        assert!((clip.left..clip.right).contains(&x));
                        assert!((clip.top..clip.bottom).contains(&y));
                    }
                }
                for t in 0..=zoom.scale(28) {
                    let x = zoom.scale(a.x) + t * dx.signum();
                    let y = zoom.scale(a.y) + t;
                    assert_ne!(dst.ink[(y * size.w + x) as usize], 0);
                }
            }
        }
    }

    #[test]
    fn road_uv_never_crosses_strip_patch_or_padding_and_blends_once() {
        let size = Resolution { w: 22, h: 22 };
        for zoom in Zoom::ALL {
            let d = density(zoom);
            let mut dst = Surface::world(size, Some([0; 4]));
            dst.grid.zoom = zoom;
            dst.pixels.fill(77);
            let background = 0xff12_3456;
            for (row, id) in [1, 2, 3, 11].into_iter().enumerate() {
                for patch in [false, true] {
                    let mut atlas = Level {
                        w: 64 * d,
                        pixels: vec![0xffff00ff; 64 * 64 * d * d],
                        mask: vec![],
                        anchor: [0; 2],
                    };
                    let (l, w, h) = if patch { (48, 15, 15) } else { (0, 48, 16) };
                    let offset = row * 16 * d * atlas.w + l * d;
                    let ink = 0x8030_2010;
                    for y in 0..h * d {
                        let j = offset + y * atlas.w;
                        atlas.pixels[j..j + w * d].fill(ink);
                    }
                    atlas.pixels[offset] = 0;
                    atlas.pixels[offset + (h * d - 1) * atlas.w + w * d - 1] = 0xffcc_8844;
                    dst.ink.fill(background);
                    rgba(&mut dst, &atlas, quad(), id, patch, Clip::full(size));
                    let end = zoom.scale(8) as usize;
                    for (i, &pixel) in dst.ink.iter().enumerate() {
                        let (x, y) = (i % dst.stride(), i / dst.stride());
                        let expected = if i == 0 || x > end || y > end {
                            background
                        } else if x == end && y == end {
                            0xffcc_8844
                        } else {
                            over(ink, background)
                        };
                        assert_eq!(pixel, expected, "{zoom:?} {id} {patch} {x} {y}");
                    }
                    assert!(dst.pixels.iter().all(|&p| p == 77));
                }
            }
        }
    }

    #[test]
    fn road_clipping_preserves_land_light_and_flat_water() {
        let mut dst = Surface::world(Resolution { w: 6, h: 5 }, Some([0; 4]));
        let atlas = Level {
            w: 64,
            pixels: vec![0xff808080; 64 * 64],
            mask: vec![],
            anchor: [0; 2],
        };
        let vertices = quad().map(|mut p| {
            p.light = p.x * 16;
            p.moved(-2, -2)
        });
        for id in [1, 2, 3, 11] {
            dst.ink.fill(0);
            let clip = Clip::full(dst.size);
            rgba(&mut dst, &atlas, vertices, id, false, clip);
            for row in dst.ink.as_chunks::<6>().0 {
                assert_eq!(row[2], 0xff808080);
                if id == 3 {
                    assert!(row.iter().all(|&c| c == row[2]));
                } else {
                    assert!(row.windows(2).all(|p| p[0] < p[1]));
                }
            }
        }
    }
}
