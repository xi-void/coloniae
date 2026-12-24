//! CPU triangle rasterizer. Integer barycentric interpolation of 8.8 UVs
//! and vertex light. Screen coverage is independent of the DOS scan converter.
use super::{Resolution, Surface};
use crate::assets::{Graphics, Material};

#[derive(Clone, Copy, Debug)]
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
    let interp = |u: [i32; 3], p: i32, q: i32, r: i32| {
        let weighted = i64::from(p) * i64::from(u[0])
            + i64::from(q) * i64::from(u[1])
            + i64::from(r) * i64::from(u[2]);
        (weighted / i64::from(area)) as usize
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
