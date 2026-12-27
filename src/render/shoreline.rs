//! Cosmetic Greenland coast. Fit arcs to the actual land/water half-edges,
//! then sample a periodic distance field on the same lattice as the terrain.
//! Positive distance points out to sea. No simulation geometry is replaced.
use super::{
    ambient::{color, hash, mix, wave},
    camera::project,
    HEIGHT_SCALE, STEP_X, STEP_Y,
};
use crate::assets::visual::Coast;
use crate::logistics::campaign::Campaign;
use crate::world::{Direction, Node, World};
use std::collections::BTreeMap;

pub(super) fn water(face: u8) -> bool {
    matches!(face, 5 | 6 | 19)
}

#[derive(Clone, Copy, Debug)]
struct Point(f32, f32);

impl Point {
    fn toward(self, b: Self, t: f32) -> Self {
        Self(self.0 + (b.0 - self.0) * t, self.1 + (b.1 - self.1) * t)
    }
}

// One independently fitted corner. Always join at the exact edge midpoints,
// even across the seam. At a branching vertex preserve the original junction.
// For single-face tips and harbor approaches cut only the end of each leg.
fn corner(w: &World, grades: &BTreeMap<Node, u8>, n: Node, mut emit: impl FnMut(Point, Point)) {
    let faces = w.triangles(n).map(water);
    let crossings = |i: usize| faces[i] != faces[(i + 1) % 6];
    let mut edges = (0..6).filter(|&i| crossings(i));
    let Some(i) = edges.next() else { return };
    let j = edges.next().unwrap();
    let point = |p| {
        let (x, mut y) = project(w, p);
        if let Some(&grade) = grades.get(&w.wrap(p)) {
            y += (i32::from(w.elevation(p)) - i32::from(grade)) * HEIGHT_SCALE;
        }
        Point(x as f32, y as f32)
    };
    let v = point(n);
    let mid = |k: usize| v.toward(point(n.adjacent(Direction::ALL[k])), 0.5);
    // Clockwise slot k is immediately before direction k. Orient each
    // segment with the wet face on its left in screen coordinates.
    if edges.next().is_some() {
        for k in (0..6).filter(|&k| crossings(k)) {
            if faces[k] {
                emit(v, mid(k))
            } else {
                emit(mid(k), v)
            }
        }
        return;
    }
    let (a, b) = if faces[i] {
        (mid(j), mid(i))
    } else {
        (mid(i), mid(j))
    };
    let harbor = w.harbor(n) || Direction::ALL.iter().any(|&d| w.harbor(n.adjacent(d)));
    let tip = matches!(j - i, 1 | 5);
    let (reach, handle) = if harbor {
        (0.30, 0.7)
    } else if tip {
        (0.72, 0.6)
    } else {
        (1., 0.31)
    };
    let start = v.toward(a, reach);
    let end = v.toward(b, reach);
    let c = start.toward(v, handle);
    let d = end.toward(v, handle);
    if reach < 1. {
        emit(a, start);
    }
    let mut last = start;
    for k in 1..=6 {
        let t = k as f32 / 6.;
        let inner = c.toward(d, t);
        let q = start
            .toward(c, t)
            .toward(inner, t)
            .toward(inner.toward(d.toward(end, t), t), t);
        emit(last, q);
        last = q;
    }
    if reach < 1. {
        emit(end, b);
    }
}

// The fine lattice carries sign only in the band where the fitted coast can
// change sides. The coarser one extends the depth ramp into open water.
// Both pitches divide the full map periods, including odd column counts.
struct Grid<const STEP: i32> {
    width: i32,
    height: i32,
    cells: Vec<i16>,
    bank: Vec<u8>,
}
impl<const STEP: i32> Grid<STEP> {
    fn new(w: &World) -> Self {
        let width = w.width() * STEP_X / STEP;
        let height = w.height() * STEP_Y / STEP;
        Self {
            width,
            height,
            bank: if STEP == 4 {
                vec![0; (width * height) as usize]
            } else {
                Vec::new()
            },
            cells: vec![i16::MAX; (width * height) as usize],
        }
    }

    fn line(&mut self, a: Point, b: Point, radius: i32, bank: u8) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx * dx + dy * dy;
        if len < 0.001 {
            return;
        }
        let left = (a.0.min(b.0).floor() as i32 - radius).div_euclid(STEP);
        let right = (a.0.max(b.0).ceil() as i32 + radius).div_euclid(STEP);
        let top = (a.1.min(b.1).floor() as i32 - radius).div_euclid(STEP);
        let bottom = (a.1.max(b.1).ceil() as i32 + radius).div_euclid(STEP);
        for y in top..=bottom {
            let row = y.rem_euclid(self.height) * self.width;
            let py = (y * STEP) as f32 - a.1;
            let mut col = left.rem_euclid(self.width);
            for x in left..=right {
                let px = (x * STEP) as f32 - a.0;
                let t = ((px * dx + py * dy) / len).clamp(0., 1.);
                let (u, v) = (px - dx * t, py - dy * t);
                let dist = ((u * u + v * v).sqrt() * 16. + 0.5) as i16;
                let here = &mut self.cells[(row + col) as usize];
                if dist < here.abs() {
                    if STEP == 4 {
                        self.bank[(row + col) as usize] = bank;
                    }
                    *here = if STEP == 4 && dy * px < dx * py {
                        -dist
                    } else {
                        dist
                    };
                }
                col += 1;
                if col == self.width {
                    col = 0;
                }
            }
        }
    }

    #[inline]
    fn sample(&self, x: i32, y: i32, limit: i32) -> i32 {
        // Avoid interpolating across unpopulated fine cells on the back of a bank.
        if STEP == 4 && self.cells[(y / STEP * self.width + x / STEP) as usize].abs() > 22 * 16 {
            return limit;
        }
        self.linear(x, y, |index| {
            i32::from(self.cells[index]).clamp(-limit, limit)
        })
    }

    #[inline]
    fn linear(&self, x: i32, y: i32, value: impl Fn(usize) -> i32) -> i32 {
        let (i, j) = (x / STEP, y / STEP);
        let (fx, fy) = (x % STEP, y % STEP);
        let next = if i + 1 == self.width { 0 } else { i + 1 };
        let row = |r| {
            let at = |c| value((r * self.width + c) as usize);
            at(i) * (STEP - fx) + at(next) * fx
        };
        (row(j) * (STEP - fy) + row(if j + 1 == self.height { 0 } else { j + 1 }) * fy)
            / (STEP * STEP)
    }
}

pub(super) struct Field {
    close: Grid<4>,
    far: Grid<14>,
    // Only coastal vertices can change the depth map on a sight or grade update.
    corners: Vec<(Node, bool, u8)>,
}

fn visible(w: &World, n: Node, campaign: Option<&Campaign>) -> bool {
    campaign.is_none_or(|c| {
        c.seen(n)
            || Direction::ALL
                .into_iter()
                .any(|d| c.seen(w.neighbour(n, d)))
    })
}

impl Field {
    pub fn changed(
        &self,
        w: &World,
        grades: &BTreeMap<Node, u8>,
        campaign: Option<&Campaign>,
    ) -> bool {
        self.corners.iter().any(|&(n, seen, h)| {
            visible(w, n, campaign) != seen
                || grades.get(&n).copied().unwrap_or_else(|| w.elevation(n)) != h
        })
    }

    pub fn new(w: &World, grades: &BTreeMap<Node, u8>, campaign: Option<&Campaign>) -> Self {
        let mut close = Grid::new(w);
        let mut far = Grid::new(w);
        let mut corners = Vec::new();
        for y in 0..w.height() {
            for x in 0..w.width() {
                let n = Node { x, y };
                let faces = w.triangles(n).map(water);
                if faces.iter().all(|&f| f == faces[0]) {
                    continue;
                }
                let seen = visible(w, n, campaign);
                corners.push((
                    n,
                    seen,
                    grades.get(&n).copied().unwrap_or_else(|| w.elevation(n)),
                ));
                // Do not announce unexplored islands through the color of distant water.
                if !seen {
                    continue;
                }
                // Transfer the adjoining bank's character across the cut, so
                // snow and stone don't acquire triangular patches of orange.
                let mut bank = 0;
                let mut count = 0;
                for g in w.triangles(n).into_iter().filter(|&g| !water(g)) {
                    count += 1;
                    bank += match g {
                        2 => 255,
                        1 | 3 | 11..=13 | 16..=22 => 128,
                        _ => 0,
                    };
                }
                let mut first = None;
                let mut last = None;
                corner(w, grades, n, |a, b| {
                    close.line(a, b, 28, (bank / count) as u8);
                    first.get_or_insert(a);
                    last = Some(b);
                });
                // One chord suffices for the coarser depth estimate offshore.
                if let (Some(a), Some(b)) = (first, last) {
                    far.line(a, b, 168, 0);
                }
            }
        }
        Self {
            close,
            far,
            corners,
        }
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        size_of_val(self.close.cells.as_slice())
            + self.close.bank.len()
            + size_of_val(self.far.cells.as_slice())
            + self.corners.capacity() * size_of::<(Node, bool, u8)>()
    }
    // Return sixteenths of a native pixel. Away from the cut use the
    // actual rasterized face for sign, including on steep, folded relief.
    fn distance(&self, x: i32, y: i32, wet: bool) -> i32 {
        let d = self.close.sample(x, y, 28 * 16);
        if d.abs() < 15 * 16 {
            return d;
        }
        if !wet {
            return -d.abs();
        }
        let deep = self.far.sample(x, y, 168 * 16).abs();
        let k = (d.abs() - 15 * 16).min(10 * 16);
        d.abs() + (deep - d.abs()) * k / (10 * 16)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Wave {
    phase: u8,
    glint: u8,
    grain: u8,
    distance: [u8; 2],
    ripple: u8,
    cells: u8,
}

impl Field {
    pub fn prepare(
        &self,
        x: i32,
        y: i32,
        wet: bool,
        ink: &mut u32,
        palette: Coast,
    ) -> Option<Wave> {
        let (width, height) = (self.close.width * 4, self.close.height * 4);
        let d = self.distance(x, y, wet);
        if d < -21 * 16 {
            return None;
        }
        // Integer cycle counts close every frequency over the torus.
        let cycle = |p: i32, period: i32, span: i32| p * 256 * (period / span).max(1) / period;
        let u = |span| cycle(x, width, span);
        let v = |span| cycle(y, height, span);
        let grain = hash(x, y);
        let drift = wave(u(121) + v(87)) + wave(v(157) - u(203));
        let chop = wave(u(38) - v(31) + drift / 3) + wave(v(17) + u(25));
        let d = d + drift / 9 + chop / 17 + (grain - 128) / 24;
        let pattern = wave(u(68) + v(19) + drift / 5) + wave(u(47) - v(32) + chop / 6);
        let caustic = (wave(u(31) + v(39) + pattern / 8) + wave(v(16) - u(71) + drift / 6)).abs();
        let bottom = drift / 32 + chop / 28 + pattern / 30 + (grain - 128) / 19;
        let tint = |c| {
            mix(
                c,
                if bottom < 0 { 0xff653b52 } else { 0xffffefb8 },
                bottom.abs(),
            )
        };
        // Supply the beach substrate on the seaward side of a cut.
        let cold = if d < 22 * 16 {
            self.close.linear(x, y, |i| i32::from(self.close.bank[i]))
        } else {
            0
        };
        let bank = if cold < 128 {
            mix(color(palette.sand), color(palette.stone), cold * 2)
        } else {
            mix(color(palette.stone), color(palette.ice), (cold - 128) * 2)
        };
        let sand = tint(bank);
        let mut base = if wet { sand } else { *ink };
        if d < 0 {
            // End the transition inland of the largest normal corner cut.
            base = mix(base, sand, (18 * 16 + d) * 2);
        } else {
            let depth = (d + (pattern / 2 + drift / 3) * d.min(600) / 600).max(0);
            let stops = [
                (17, palette.shallows),
                (47, palette.lagoon),
                (92, palette.sea),
                (168, palette.deep),
            ];
            let mut a = (0, bank);
            for b in stops {
                if depth <= b.0 * 16 {
                    base = mix(
                        a.1,
                        color(b.1),
                        (depth - a.0 * 16) * 255 / ((b.0 - a.0) * 16),
                    );
                    break;
                }
                a = (b.0, color(b.1));
                base = a.1;
            }
            base = tint(base);
        }

        *ink = base;
        Some(Wave {
            distance: (d as i16).to_ne_bytes(),
            phase: (drift / 6 + chop / 28) as u8,
            grain: grain as u8,
            glint: (u(207) + v(29) + drift / 6 + pattern / 12) as u8,
            ripple: (v(41) - u(173) + chop / 12 + wave(u(241) + v(201)) / 2) as u8,
            cells: caustic.min(255) as u8,
        })
    }
}

impl Wave {
    pub fn shore(self) -> bool {
        i16::from_ne_bytes(self.distance).abs() < 10 * 16
    }

    #[inline]
    pub fn animate(&self, mut c: u32, palette: Coast, tick: i32) -> u32 {
        let cream = color(palette.foam);
        let s = self;
        let grain = i32::from(s.grain);
        let d = i32::from(i16::from_ne_bytes(s.distance));
        let t = i32::from(s.phase) + tick * 2;
        let crest = wave(t);
        let edge = d + crest / 2;
        if d < 10 * 16 {
            // The sand in the wash stays wet a little beyond peak run-up.
            let wet =
                (110 + (d + wave(t - 34) / 4) * 3 / 4).clamp(0, 110) * (160 - d).min(160) / 160;
            c = mix(c, 0xffa65e48, wet);
        }
        if edge >= 0 {
            if d < 10 * 16 {
                c = mix(
                    c,
                    color(palette.shallows),
                    (68 + edge / 3).min(105) * (160 - d).min(160) / 160,
                );
            }
            let glint = wave(i32::from(s.glint) + tick * 2);
            let ripple = wave(i32::from(s.ripple) - tick);
            let sparkle = (glint + ripple - 232).max(0);
            let shine = (glint - 92).max(0) * (ripple + 128) / 220;
            c = mix(c, 0xffafffe3, shine + (glint + ripple + 256) / 39);
            if sparkle > 0 && grain > 234 {
                c = mix(c, cream, sparkle * 7)
            }
            if d < 48 * 16 {
                let glow = (29 - (i32::from(s.cells) - 30 - glint / 7).abs()).max(0);
                c = mix(c, 0xfffaffbc, glow * (48 * 16 - d) / 254);
                // Detached crest moving towards the beach, broken by the undertow.
                let travel = (t * 2 + d / 2) & 255;
                let strength = (20 - (travel - 76).abs()).max(0) * (ripple + 140) / 54;
                c = mix(c, cream, strength * (48 * 16 - d) / 768);
            }
        }
        if edge.abs() < 96 {
            let advancing = wave(t + 64);
            let bubbles = (grain - 128) / 7;
            let lip = (18 + bubbles + advancing / 15).max(4);
            let froth = if edge.abs() < lip {
                196 + advancing / 3
            } else if edge > 0 && grain > 169 + edge - advancing / 3 {
                155 - edge
            } else {
                0
            };
            c = mix(c, cream, froth);
        }

        c
    }
}

#[cfg(test)]
mod tests;
