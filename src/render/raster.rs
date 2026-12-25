//! CPU triangle rasterizer. Integer barycentric interpolation of 8.8 UVs
//! and vertex light. Screen coverage is independent of the DOS scan converter.
use super::{Resolution, Surface};
use crate::assets::{Graphics, Material};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Vertex {
    pub x: i32,
    pub y: i32,
    pub light: i32,
}

impl Vertex {
    pub fn moved(self, x: i32, y: i32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }
}

/// Half-open screen region. The previous terrain remains valid outside it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Clip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Clip {
    pub fn full(size: Resolution) -> Self {
        Self {
            left: 0,
            top: 0,
            right: size.w,
            bottom: size.h,
        }
    }

    pub fn empty(size: Resolution) -> Self {
        Self {
            left: size.w,
            top: size.h,
            right: 0,
            bottom: 0,
        }
    }

    pub fn include(&mut self, corners: [Vertex; 4], size: Resolution) {
        if !Self::full(size).intersects(corners) {
            return;
        }
        for v in corners {
            self.left = self.left.min((v.x - 1).max(0));
            self.top = self.top.min((v.y - 1).max(0));
            self.right = self.right.max((v.x + 2).min(size.w));
            self.bottom = self.bottom.max((v.y + 2).min(size.h));
        }
    }

    pub fn clear(self, dst: &mut Surface) {
        if self.left >= self.right {
            return;
        }
        for y in self.top..self.bottom {
            let row = y as usize * dst.stride();
            dst[row + self.left as usize..row + self.right as usize].fill(0);
        }
    }

    pub fn intersects(self, points: [Vertex; 4]) -> bool {
        self.left < self.right
            && self.top < self.bottom
            && !points.iter().all(|v| v.x + 1 < self.left)
            && !points.iter().all(|v| v.x > self.right)
            && !points.iter().all(|v| v.y + 1 < self.top)
            && !points.iter().all(|v| v.y > self.bottom)
    }
}

fn edge(a: Vertex, b: Vertex, x: i32, y: i32) -> i32 {
    (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x)
}

// Covered weights are nonnegative and sum to area. UVs are unsigned
// 8.8 words, light is smaller. For area <= 2^16 the numerator is < 2^32.
// Rounding the reciprocal up therefore adds < 1/2^16 to the quotient,
// less than one remainder unit. Truncation is exact, even on boundaries.
fn normalizer(area: i32) -> impl Fn(i64) -> usize {
    let scale = (1_u64 << 48).div_ceil(area as u64);
    move |weighted| {
        debug_assert!((0..=i64::from(area) * 65535).contains(&weighted));
        if area <= 65536 {
            ((weighted as u64 * scale) >> 48) as usize
        } else {
            (weighted / i64::from(area)) as usize
        }
    }
}

pub(super) fn triangle(
    dst: &mut Surface,
    gfx: &Graphics,
    v: [Vertex; 3],
    mat: Material,
    transparent: bool,
    clip: Clip,
) {
    let stride = dst.stride();
    let [a, b, c] = v;
    let x0 = clip.left.max(a.x.min(b.x).min(c.x));
    let x1 = (clip.right - 1).min(a.x.max(b.x).max(c.x));
    let y0 = clip.top.max(a.y.min(b.y).min(c.y));
    let y1 = (clip.bottom - 1).min(a.y.max(b.y).max(c.y));
    let area = edge(a, b, c.x, c.y);
    if x0 > x1 || y0 > y1 || area == 0 {
        return;
    }
    let sign = area.signum();
    let area = area.abs();
    let normalize = normalizer(area);
    let interp = |u: [i32; 3], p: i32, q: i32, r: i32| {
        let weighted = i64::from(p) * i64::from(u[0])
            + i64::from(q) * i64::from(u[1])
            + i64::from(r) * i64::from(u[2]);
        normalize(weighted)
    };
    let us = mat.uv.map(|p| p[0]);
    let vs = mat.uv.map(|p| p[1]);
    let lights = v.map(|pt| pt.light);
    for y in y0..=y1 {
        let mut p = edge(b, c, x0, y) * sign;
        let mut q = edge(c, a, x0, y) * sign;
        let row = &mut dst[y as usize * stride..][..stride];
        for pixel in &mut row[x0 as usize..=x1 as usize] {
            let r = area - p - q;
            if p >= 0 && q >= 0 && r >= 0 {
                let u = interp(us, p, q, r) >> 8;
                let v = interp(vs, p, q, r) >> 8;
                let index = gfx.page[v * 256 + u];
                if !transparent || index != 0 {
                    let light = if mat.flat {
                        64
                    } else {
                        interp(lights, p, q, r)
                    };
                    *pixel = gfx.shades[light * 256 + usize::from(index)];
                }
            }
            p += (b.y - c.y) * sign;
            q += (c.y - a.y) * sign;
        }
    }
}

#[test]
fn interpolation_preserves_integer_boundaries() {
    for area in 1..=65537 {
        let divide = normalizer(area);
        for value in [1, 16, 64, 128, 255, 256, 65280, 65535] {
            let exact = i64::from(area) * value;
            assert_eq!(divide(exact - 1), value as usize - 1);
            assert_eq!(divide(exact), value as usize);
        }
    }
}
