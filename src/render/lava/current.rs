//! Advect an elongated heat pattern in short, overlapping intervals.
//! Both phases move in the same local direction. Neither has to stretch
//! indefinitely at a bend or at the bottom of a pool.
use super::{gradient::Current, hash};
use std::sync::OnceLock;

const SIDE: i32 = 224;
const AREA: usize = (SIDE * SIDE) as usize;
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
    let mut field = Vec::with_capacity(AREA);
    for y in 0..SIDE {
        for x in 0..SIDE {
            field.push(
                noise(x, y, 2) * 2 + noise(x, y, 4) + noise(x, y, 8) * 2 / 3 + noise(x, y, 14) / 4,
            );
        }
    }
    let mut table = Vec::with_capacity(8 * AREA);
    for &(dx, dy) in &AXES[..8] {
        let offsets: Vec<_> = (-13..=13)
            .map(|k: i32| ((dx * k + 128) >> 8, (dy * k + 128) >> 8, 16 - k.abs()))
            .collect();
        for y in 0..SIDE {
            for x in 0..SIDE {
                let mut sum = 0;
                for &(i, j, w) in &offsets {
                    let col = (x + i + SIDE) % SIDE;
                    let row = (y + j + SIDE) % SIDE;
                    sum += field[(row * SIDE + col) as usize] * w;
                }
                table.push((128 + sum / 275).clamp(0, 255) as u8);
            }
        }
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
    let at = |a, b| (b * SIDE + a) as usize;
    let (nx, ny) = ((col + 1) % SIDE, (row + 1) % SIDE);
    let sample = |index: usize| {
        let get = |a, b| i32::from(table[index * AREA + at(a, b)]);
        let line = |b| get(col, b) * (256 - fx) + get(nx, b) * fx;
        (line(row) * (256 - fy) + line(ny) * fy) >> 16
    };
    let f = i32::from(angle & 15);
    (sample(i) * (16 - f) + sample((i + 1) % 8) * f) >> 4
}

pub(super) fn temperature(x: u8, y: u8, current: Current, tick: i32) -> i32 {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    let table = TABLE.get_or_init(streaks);
    let (dx, dy) = current.velocity();
    let layer = |step: i32, age: i32| {
        let u = ((i32::from(x) + step * 79) << 8) - dx * age;
        let v = ((i32::from(y) + step * 53) << 8) - dy * age;
        lookup(table, u, v, current.angle) - 128
    };
    let step = tick / 64;
    let age = tick % 64;
    let a = layer(step, age);
    let b = layer((step + 1) & 7, age - 64);
    // Smoothstep, with a small variance correction halfway through.
    let f = age * age * (192 - 2 * age) / 1024;
    let value = (a * (256 - f) + b * f) * (256 + f * (256 - f) / 160) / 65536;
    value * 5 / 6 + (value - 40).max(0) * 5 / 4
}
