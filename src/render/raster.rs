//! CPU triangle rasterizer. Integer barycentric interpolation of 8.8 UVs
//! and vertex light. Screen coverage is independent of the DOS scan converter.
use super::{Resolution, Surface};
use crate::assets::{
    visual::{over, scale, shade, Texture, FLOWER_MEADOW, GREENLAND, HEIGHT, WIDTH},
    Graphics, Material,
};

/// Each painted material contributes its share of the six incident faces
/// at a node. Meadow detail belongs exclusively to its authored face.
/// Exclude installed materials, which retain their Gold edge masks.
pub(super) struct Materials<'a> {
    layers: [Option<&'a Texture>; GREENLAND.len()],
    weights: [[i32; 3]; GREENLAND.len()],
    len: usize,
    ids: [u8; GREENLAND.len()],
    water: [i32; 3],
    lava: [i32; 3],
    slope: Option<super::lava::gradient::Slope>,
    damp: bool,
    irregular: bool,
    detail: Option<&'a Texture>,
}
impl<'a> Materials<'a> {
    pub fn new(
        world: &crate::world::World,
        pack: &'a crate::assets::visual::Pack,
        nodes: [crate::world::Node; 3],
        face: u8,
        grades: &std::collections::BTreeMap<crate::world::Node, u8>,
    ) -> Self {
        let mut result = Self {
            layers: [None; GREENLAND.len()],
            weights: [[0; 3]; GREENLAND.len()],
            len: 0,
            ids: [0; GREENLAND.len()],
            water: [0; 3],
            lava: [0; 3],
            slope: None,
            damp: false,
            irregular: false,
            detail: pack.detail(face),
        };
        for (i, n) in nodes.into_iter().enumerate() {
            let mut total = 0;
            for g in world.triangles(n) {
                // A standalone flower image must never become an
                // edge sample on ordinary ground, even in a partial pack.
                if g == FLOWER_MEADOW && g != face && pack.detail(g).is_none() {
                    continue;
                }
                if matches!(g, 5 | 6 | 19) {
                    result.water[i] += 1;
                }
                let Some(t) = pack.base(g) else {
                    continue;
                };
                if pack.lava.is_some() && crate::assets::visual::volcanic(g) {
                    result.lava[i] += 40;
                }
                let k = result.layers[..result.len]
                    .iter()
                    .position(|v| v.is_some_and(|tex| std::ptr::eq(tex, t)))
                    .unwrap_or(result.len);
                if k == result.len {
                    result.layers[k] = Some(t);
                    result.ids[k] = g;
                    result.irregular |= matches!(g,1..=3|11..=13|16..=22);
                    result.len += 1;
                }
                result.weights[k][i] += 1;
                total += 1;
            }
            // Every sampled corner is incident to this painted face.
            debug_assert!(total > 0);
            for w in &mut result.weights[..result.len] {
                w[i] *= 60 / total;
            }
        }
        if result.lava != [0; 3] {
            result.slope = Some(super::lava::gradient::Slope::new(world, grades, nodes));
        }
        result.damp = pack.coast.is_none() && matches!(face, 3 | 4 | 7) && result.water != [0; 3];
        result
    }

    #[inline]
    fn sample<const Q: i32>(
        &self,
        pattern: Pattern,
        pos: (i32, i32),
        light: usize,
        shadow: [u8; 4],
        bary: [i32; 3],
        normalize: &impl Fn(i64) -> usize,
    ) -> u32 {
        let [p, q, r] = bary;
        let mut total = 0;
        let mut color = 0;
        for i in 0..self.len {
            let [a, b, c] = self.weights[i];
            let mut weight = p * a + q * b + r * c;
            if weight == 0 {
                continue;
            }
            let t = self.layers[i].unwrap();
            let next = pattern.sample::<Q>(t, pos.0, pos.1, light, shadow);
            // Use the material's own painted detail to break up snow lines,
            // pool edges and rock contacts. Keep old meadow/sand mixes exact.
            if self.irregular {
                let red = ((next >> 16) & 255) as i32;
                let local = match self.ids[i] {
                    2 => (red - 189) * 3,
                    3 => (149 - red) * 2,
                    1 | 11..=13 | 18 => red - 145,
                    _ => 0,
                };
                let share = normalize(i64::from(weight)) as i32;
                weight *= (90 + share * 3 + local).clamp(32, 384);
            }
            let next = pattern.annotate(t, next);
            total += weight;
            if total == weight {
                color = next;
            } else {
                let m =
                    ((i64::from(weight) * 255 + i64::from(total) / 2) / i64::from(total)) as u32;
                color = scale(next, m) + scale(color, 255 - m);
            }
        }
        if self.damp {
            let [a, b, c] = self.water;
            let amount = normalize(i64::from((p * a + q * b + r * c) * 10)) as u32;
            color = (color & 0xff000000) | (scale(color, 255 - amount) & 0xffffff);
        }
        color
    }
}

type Paint<'a> = (&'a Texture, Pattern, Option<&'a Materials<'a>>);

/// Project a seamless artist tile onto the same native sample lattice as
/// the triangles. A smaller divisor handles nonstandard map periods.
#[derive(Clone, Copy)]
pub(super) struct Pattern {
    pub origin: (i32, i32),
    pub level: usize,
    pub scale: (i32, i32),
    pub fringe: bool,
    pub highlight: bool,
    pub damp_strip: bool,
}
impl Pattern {
    pub fn new(world: &crate::world::World, camera: super::Camera) -> Self {
        let ((x, y), grid) = camera.viewport();
        // A 1/2/4-span tile covers 4/8/16 map columns and rows.
        // On smaller periods repeat an integer number of complete tiles.
        let period = |n: i32| 1 << n.trailing_zeros().min(4);
        Self {
            origin: (
                grid.zoom.scale(x) + grid.bias.0,
                grid.zoom.scale(y) + grid.bias.1,
            ),
            level: grid.zoom.level(),
            scale: (16 / period(world.width()), 16 / period(world.height())),
            fringe: false,
            highlight: false,
            damp_strip: false,
        }
    }
    #[inline]
    fn annotate(self, t: &Texture, color: u32) -> u32 {
        if self.highlight {
            super::coverage::highlight(t.origin, color, 0)
        } else {
            color
        }
    }

    #[inline]
    fn sample<const Q: i32>(
        self,
        t: &Texture,
        x: i32,
        y: i32,
        light: usize,
        shadow: [u8; 4],
    ) -> u32 {
        // Keep the divisors constant in each arm of this hot path.
        let lookup = |span: i32| {
            let w = WIDTH as i32 * Q * span / 4;
            let h = HEIGHT as i32 * Q * span / 4;
            let wrap = |v: i32, scale: i32, period: i32| {
                (v * (scale * span / 4).max(1)).rem_euclid(period)
            };
            let u = wrap(self.origin.0 + x, self.scale.0, w);
            let v = wrap(self.origin.1 + y, self.scale.1, h);
            t.levels[self.level].pixels[(v * w + u) as usize]
        };
        let c = match t.span {
            1 => lookup(1),
            2 => lookup(2),
            _ => lookup(4),
        };
        let color = illuminate(c, light, t.light);
        if self.fringe {
            shade(color, shadow)
        } else {
            color
        }
    }
}

#[inline]
fn illuminate(c: u32, light: usize, gain: [u8; 3]) -> u32 {
    let [a, r, g, b] = c.to_be_bytes();
    let delta = light.min(128) as i32 - 64;
    let lit = |v: u8, gain: u8| {
        let shift = delta * i32::from(gain) * i32::from(a) / (64 * 255);
        (i32::from(v) + shift).clamp(0, i32::from(a)) as u8
    };
    u32::from_be_bytes([a, lit(r, gain[0]), lit(g, gain[1]), lit(b, gain[2])])
}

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
            let range = row + self.left as usize..row + self.right as usize;
            dst[range.clone()].fill(0);
            if !dst.ink.is_empty() {
                if let Some(t) = &mut dst.trace {
                    t.ids[range.clone()].fill(0);
                }
                if !dst.surf.is_empty() {
                    dst.surf[range.clone()].fill(Default::default());
                }
                dst.ink[range].fill(0);
            }
        }
    }

    // Convert damage once per strip, outside the visible tile loop.
    pub fn native(self, grid: super::camera::Grid) -> Self {
        let (left, top) = grid.source((self.left, self.top));
        let (right, bottom) = grid.source((self.right - 1, self.bottom - 1));
        Self {
            left,
            top,
            right: right + 1,
            bottom: bottom + 1,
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

// Keep the camera's quarter-pixel lattice through interpolation so the
// denser road sheets are sampled at display resolution. Both triangles
// include the outer edges. Only the first owns their shared diagonal.
pub(super) fn road_triangle(
    dst: &mut Surface,
    atlas: &crate::assets::visual::Level,
    vertices: [Vertex; 3],
    material: Material,
    second: bool,
    clip: Clip,
) {
    let q = dst.grid.zoom.quarters();
    let (bx, by) = dst.grid.bias;
    let [a, b, c] = vertices.map(|v| Vertex {
        x: v.x * q - 4 * bx,
        y: v.y * q - 4 * by,
        ..v
    });
    let area = edge(a, b, c.x, c.y);
    if area == 0 {
        return;
    }
    let sign = area.signum();
    let area = area.abs();
    let normalize = normalizer(area);
    let x0 = (a.x.min(b.x).min(c.x) + 3).div_euclid(4).max(clip.left);
    let x1 = a.x.max(b.x).max(c.x).div_euclid(4).min(clip.right - 1);
    let y0 = (a.y.min(b.y).min(c.y) + 3).div_euclid(4).max(clip.top);
    let y1 = a.y.max(b.y).max(c.y).div_euclid(4).min(clip.bottom - 1);
    if x0 > x1 || y0 > y1 {
        return;
    }
    let [[u0, v0], [u1, v1], [u2, v2]] = material.uv;
    for y in y0..=y1 {
        let start = y as usize * dst.stride();
        for x in x0..=x1 {
            let p = edge(b, c, 4 * x, 4 * y) * sign;
            let q = edge(c, a, 4 * x, 4 * y) * sign;
            let r = area - p - q;
            if p < 0 || q < 0 || r < i32::from(second) {
                continue;
            }
            let interpolate = |a, b, c| {
                normalize(
                    i64::from(p) * i64::from(a)
                        + i64::from(q) * i64::from(b)
                        + i64::from(r) * i64::from(c),
                )
            };
            // Convex weights and texel-centred endpoints keep each UV
            // inside its own rectangle, even at a clipped corner.
            let u = interpolate(u0, u1, u2) >> 8;
            let v = interpolate(v0, v1, v2) >> 8;
            let mut color = atlas.pixels[v * atlas.w + u];
            if color == 0 {
                continue;
            }
            if !material.flat {
                color = illuminate(color, interpolate(a.light, b.light, c.light), [32, 29, 22]);
            }
            let i = start + x as usize;
            if let Some(t) = &mut dst.trace {
                color = t.road_pixel(i, color);
            }
            dst.ink[i] = over(color, dst.ink[i]);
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
    paint(dst, gfx, v, mat, transparent, clip, None)
}

pub(super) fn paint(
    dst: &mut Surface,
    gfx: &Graphics,
    v: [Vertex; 3],
    mat: Material,
    transparent: bool,
    clip: Clip,
    texture: Option<Paint<'_>>,
) {
    // Specialize common integer strides. No full-size intermediate image,
    // no rounded triangle corners, including narrow transparent road quads.
    macro_rules! draw {
        ($q:literal) => {
            if dst.ink.is_empty() {
                sampled::<$q, false>(dst, gfx, v, mat, transparent, clip, None)
            } else {
                sampled::<$q, true>(dst, gfx, v, mat, transparent, clip, texture)
            }
        };
    }
    match dst.grid.zoom.quarters() {
        1 => draw!(1),
        2 => draw!(2),
        3 => draw!(3),
        4 => draw!(4),
        6 => draw!(6),
        8 => draw!(8),
        _ => unreachable!(),
    }
}

fn sampled<const Q: i32, const ART: bool>(
    dst: &mut Surface,
    gfx: &Graphics,
    v: [Vertex; 3],
    mat: Material,
    transparent: bool,
    clip: Clip,
    texture: Option<Paint<'_>>,
) {
    let face = dst.face;
    let lava = texture
        .and_then(|(_, _, m)| m)
        .and_then(|m| m.slope.map(|s| (m.lava, s)));
    let stride = dst.stride();
    let [a, b, c] = v;
    let (bx, by) = dst.grid.bias;
    // Invert source = floor(4 * (pixel + bias) / Q) for a half-open run.
    let first = |p: i32| (p * Q + 3).div_euclid(4);
    let x0 = clip.left.max(first(a.x.min(b.x).min(c.x)) - bx);
    let x1 = clip.right.min(first(a.x.max(b.x).max(c.x) + 1) - bx) - 1;
    let y0 = clip.top.max(first(a.y.min(b.y).min(c.y)) - by);
    let y1 = clip.bottom.min(first(a.y.max(b.y).max(c.y) + 1) - by) - 1;
    let area = edge(a, b, c.x, c.y);
    if x0 > x1 || y0 > y1 || area == 0 {
        return;
    }
    let sign = area.signum();
    let area = area.abs();
    let normalize = normalizer(area);
    // Keep the full barycentric numerator until the final division. The
    // change for one step along a scan line is constant for all three
    // attributes, including across clipped or uncovered pixels.
    let dp = (b.y - c.y) * sign;
    let dq = (c.y - a.y) * sign;
    let us = mat.uv.map(|p| p[0]);
    let vs = mat.uv.map(|p| p[1]);
    let lights = v.map(|pt| pt.light);
    let dot = |[a, b, c]: [i32; 3], p, q, r| {
        i64::from(p) * i64::from(a) + i64::from(q) * i64::from(b) + i64::from(r) * i64::from(c)
    };
    let delta = |values| dot(values, dp, dq, -dp - dq);
    let (du, dv, dl) = (delta(us), delta(vs), delta(lights));
    let sx = (x0 + bx) * 4 / Q;
    for y in y0..=y1 {
        let sy = (y + by) * 4 / Q;
        let mut p = edge(b, c, sx, sy) * sign;
        let mut q = edge(c, a, sx, sy) * sign;
        let mut phase = (x0 + bx) * 4 % Q;
        let start = |values| dot(values, p, q, area - p - q);
        let (mut u, mut v, mut light) = (start(us), start(vs), start(lights));
        let start = y as usize * stride + x0 as usize;
        for (i, pixel) in dst.pixels[start..=y as usize * stride + x1 as usize]
            .iter_mut()
            .enumerate()
        {
            let r = area - p - q;
            if p >= 0 && q >= 0 && r >= 0 {
                let u = normalize(u) >> 8;
                let v = normalize(v) >> 8;
                let index = gfx.page[v * 256 + u];
                if !transparent || index != 0 {
                    let light = if mat.flat { 64 } else { normalize(light) };
                    if ART {
                        let pos = (x0 + i as i32, y);
                        if !dst.surf.is_empty() {
                            dst.surf[start + i] = match (face, lava) {
                                (
                                    super::ambient::Sample::Face { raw, fringe, .. },
                                    Some((weights, slope)),
                                ) => {
                                    // Six incident faces give a continuous 0..240 share.
                                    // Keep an isolated hot face legible at its centre.
                                    let mut heat = normalize(dot(weights, p, q, r));
                                    if crate::assets::visual::volcanic(raw) {
                                        heat =
                                            heat.max(normalize(i64::from(p.min(q).min(r)) * 600));
                                    }
                                    super::ambient::Sample::Face {
                                        raw,
                                        fringe,
                                        amount: heat as u8,
                                        current: slope.current(p, q, r, area),
                                    }
                                }
                                _ => face,
                            };
                        }
                        dst.ink[start + i] = texture.map_or(0, |(t, pattern, mix)| {
                            let sample = |tex| {
                                pattern.annotate(
                                    tex,
                                    pattern.sample::<Q>(tex, pos.0, pos.1, light, dst.shadow),
                                )
                            };
                            let base = if let Some(m) = mix.filter(|m| m.len > 1 || m.damp) {
                                m.sample::<Q>(
                                    pattern,
                                    pos,
                                    light,
                                    dst.shadow,
                                    [p, q, r],
                                    &normalize,
                                )
                            } else if pattern.damp_strip {
                                // Continue the average three-water corner level
                                // across the installed boundary silhouette.
                                let c = sample(t);
                                (c & 0xff000000) | (scale(c, 225) & 0xffffff)
                            } else {
                                sample(t)
                            };
                            match mix.and_then(|m| m.detail) {
                                Some(detail) => over(sample(detail), base),
                                None => base,
                            }
                        });
                        if let Some(t) = &mut dst.trace {
                            t.raster(
                                start + i,
                                &mut dst.ink[start + i],
                                texture.is_some(),
                                transparent,
                            );
                        }
                    }
                    *pixel = gfx.shades[light * 256 + usize::from(index)];
                }
            }
            let step = if 4 % Q == 0 {
                4 / Q
            } else {
                phase += 4;
                let step = phase / Q;
                phase %= Q;
                step
            };
            p += dp * step;
            q += dq * step;
            u += du * i64::from(step);
            v += dv * i64::from(step);
            light += dl * i64::from(step);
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
