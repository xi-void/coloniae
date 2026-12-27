//! Advect an elongated heat pattern in short, overlapping intervals.
//! Both phases move in the same local direction. Neither has to stretch
//! indefinitely at a bend or at the bottom of a pool.
use super::{gradient::Current, hash};
use std::sync::OnceLock;

const SIDE: i32 = 224;
const WIDTH: usize = SIDE as usize;
// Include a copy of the first column and first row for bilinear reads.
const STRIDE: usize = WIDTH + 1;
const AREA: usize = STRIDE * STRIDE;
// Half a turn of unit directions, scaled by 256. Reversing the flow
// changes its motion, but preserves the orientation of its streaks.
const AXES: [(i32, i32); 9] = [
    (256, 0),
    (237, 98),
    (181, 181),
    (98, 237),
    (0, 256),
    (-98, 237),
    (-181, 181),
    (-237, 98),
    (-256, 0),
];

impl Current {
    #[inline]
    pub fn velocity(self) -> (i32, i32) {
        let i = usize::from(self.angle & 127) / 16;
        let f = i32::from(self.angle & 15);
        let speed = if self.angle < 128 {
            i32::from(self.speed)
        } else {
            -i32::from(self.speed)
        };
        let component = |a, b| ((16 - f) * a + f * b) * speed / 4096;
        (
            component(AXES[i].0, AXES[i + 1].0),
            component(AXES[i].1, AXES[i + 1].1),
        )
    }
}

fn noise(x: i32, y: i32, pitch: i32) -> i32 {
    let n = SIDE / pitch;
    let (a, b) = (x / pitch, y / pitch);
    let at = |u: i32, v: i32| hash(u % n + pitch * 61, v % n + pitch * 17) - 128;
    let row = |v| at(a, v) * (pitch - x % pitch) + at(a + 1, v) * (x % pitch);
    (row(b) * (pitch - y % pitch) + row(b + 1) * (y % pitch)) / (pitch * pitch)
}

fn streaks() -> Vec<u8> {
    const RADIUS: usize = 13;
    // Extend each row once. Each tap can then accumulate an entire
    // contiguous scanline without wrapping in the inner loop.
    let mut field = vec![[0; WIDTH + 2 * RADIUS]; WIDTH];
    for (y, row) in field.iter_mut().enumerate() {
        let y = y as i32;
        for (x, v) in row[RADIUS..RADIUS + WIDTH].iter_mut().enumerate() {
            let x = x as i32;
            *v = noise(x, y, 2) * 2 + noise(x, y, 4) + noise(x, y, 8) * 2 / 3 + noise(x, y, 14) / 4;
        }
        row.copy_within(WIDTH..WIDTH + RADIUS, 0);
        row.copy_within(RADIUS..2 * RADIUS, WIDTH + RADIUS);
    }
    let mut table = Vec::with_capacity(8 * AREA);
    for &(dx, dy) in &AXES[..8] {
        let first = table.len();
        for y in 0..SIDE {
            let mut sums = [0; WIDTH];
            for k in -(RADIUS as i32)..=RADIUS as i32 {
                let col = (RADIUS as i32 + ((dx * k + 128) >> 8)) as usize;
                let row = (y + ((dy * k + 128) >> 8)).rem_euclid(SIDE) as usize;
                let weight = 16 - k.abs();
                for (sum, v) in sums.iter_mut().zip(&field[row][col..col + WIDTH]) {
                    *sum += v * weight;
                }
            }
            table.extend(sums.iter().map(|sum| (128 + sum / 275).clamp(0, 255) as u8));
            table.push(table[table.len() - WIDTH]);
        }
        table.extend_from_within(first..first + STRIDE);
    }
    table
}

/// Close each period exactly on the wrapped map, including odd widths.
pub(super) fn coordinate(p: i32, period: i32, warp: i32) -> u8 {
    let cycles = ((period + SIDE / 2) / SIDE).max(1);
    let distance = i64::from(p) * i64::from(SIDE * cycles) + i64::from(period / 2);
    ((distance / i64::from(period)) as i32 + warp).rem_euclid(SIDE) as u8
}

#[inline]
fn lookup(table: &[u8], x: i32, y: i32, angle: u8) -> i32 {
    let i = usize::from(angle & 127) / 16;
    let (fx, fy) = (x & 255, y & 255);
    let col = (x >> 8).rem_euclid(SIDE);
    let row = (y >> 8).rem_euclid(SIDE);
    let offset = row as usize * STRIDE + col as usize;
    let sample = |index: usize| {
        let start = index * AREA + offset;
        let square = &table[start..start + STRIDE + 2];
        let line = |i: usize| i32::from(square[i]) * (256 - fx) + i32::from(square[i + 1]) * fx;
        (line(0) * (256 - fy) + line(STRIDE) * fy) >> 16
    };
    let f = i32::from(angle & 15);
    (sample(i) * (16 - f) + sample((i + 1) % 8) * f) >> 4
}

/// Shared by every molten sample in a frame. Only constructed when
/// there is visible melt, so water-only views never build the table.
pub(super) struct Phase {
    table: &'static [u8],
    origins: [(i32, i32); 2],
    age: i32,
    blend: i32,
    gain: i32,
}

impl Phase {
    pub fn new(tick: i32) -> Self {
        static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
        let step = tick / 64;
        let age = tick % 64;
        // Smoothstep, with a small variance correction halfway through.
        let blend = age * age * (192 - 2 * age) / 1024;
        Self {
            table: TABLE.get_or_init(streaks),
            origins: [step, (step + 1) & 7].map(|s| (s * 79, s * 53)),
            age,
            blend,
            gain: 256 + blend * (256 - blend) / 160,
        }
    }

    #[inline]
    pub fn temperature(&self, x: u8, y: u8, angle: u8, (dx, dy): (i32, i32)) -> i32 {
        let layer = |(u, v): (i32, i32), age: i32| {
            let u = ((i32::from(x) + u) << 8) - dx * age;
            let v = ((i32::from(y) + v) << 8) - dy * age;
            lookup(self.table, u, v, angle) - 128
        };
        let a = layer(self.origins[0], self.age);
        let b = layer(self.origins[1], self.age - 64);
        let value = (a * (256 - self.blend) + b * self.blend) * self.gain / 65536;
        value * 5 / 6 + (value - 40).max(0) * 5 / 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padded_streaks_match_wrapped_filter_at_every_edge() {
        let table = Phase::new(0).table;
        assert_eq!(table.len(), 8 * AREA);
        for (i, &(dx, dy)) in AXES[..8].iter().enumerate() {
            for y in [0, 1, 13, 113, SIDE - 13, SIDE - 1, SIDE] {
                for x in [0, 1, 13, 109, SIDE - 13, SIDE - 1, SIDE] {
                    let mut sum = 0;
                    for k in -13i32..=13 {
                        let a = (x + ((dx * k + 128) >> 8)).rem_euclid(SIDE);
                        let b = (y + ((dy * k + 128) >> 8)).rem_euclid(SIDE);
                        let value = noise(a, b, 2) * 2
                            + noise(a, b, 4)
                            + noise(a, b, 8) * 2 / 3
                            + noise(a, b, 14) / 4;
                        sum += value * (16 - k.abs());
                    }
                    let expected = (128 + sum / 275).clamp(0, 255);
                    let actual = table[i * AREA + y as usize * STRIDE + x as usize];
                    assert_eq!(i32::from(actual), expected, "{i} at {x},{y}");
                }
            }
        }
    }
}
