//! Stationary basalt plates and a winding molten current. Geometry is
//! evaluated only on terrain damage. One cache entry is shared with the
//! surf pass, so a bank cannot emit both foam and lava.
use super::ambient::{color, hash, mix, wave, Sample};
use crate::assets::visual::{shade, Lava};

mod current;
pub(super) mod gradient;
use gradient::Current;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Flow {
    x: u8,
    y: u8,
    heat: u8,
    current: Current,
    vent: u8,
    seed: u8,
}

/// A 28 by 14 pixel lattice sheared by half a cell per column. Both
/// periods close even on the smallest legal sheet. The two nearest
/// centres give a crack mask. Some cells have a raised island inside.
fn plates(x: i32, y: i32, extent: (i32, i32)) -> (i32, i32, i32, i32) {
    let (u, v) = (x, 2 * y + x.div_euclid(2));
    let mut first = i32::MAX;
    let mut second = i32::MAX;
    let mut stone = 0;
    let mut height = 0;
    for j in v.div_euclid(28) - 1..=v.div_euclid(28) + 1 {
        for i in u.div_euclid(28) - 1..=u.div_euclid(28) + 1 {
            let tx = i.div_euclid(extent.0 / 28);
            let col = i.rem_euclid(extent.0 / 28);
            let row = (j - tx * (extent.0 / 56)).rem_euclid(extent.1 / 14);
            let a = u - i * 28 - 5 - hash(col, row) % 19;
            let b = v - j * 28 - 5 - hash(col + 341, row + 719) % 19;
            let d = a * a + b * b;
            if d < first {
                second = first;
                first = d;
                stone = hash(col - 806, row + 145);
                height = b;
            } else {
                second = second.min(d);
            }
        }
    }
    (stone, first, second - first, height)
}

pub(super) fn prepare(
    (x, y): (i32, i32),
    extent: (i32, i32),
    raw: u8,
    (amount, mut current): (u8, Current),
    shadow: Option<[u8; 4]>,
    ink: &mut u32,
    colors: Lava,
) -> Sample {
    let cycle = |p: i32, period: i32, span: i32| {
        (i64::from(p) * 256 * i64::from((period / span).max(1)) / i64::from(period)) as i32
    };
    let u = |span| cycle(x, extent.0, span);
    let v = |span| cycle(y, extent.1, span);
    let grain = hash(x, y) - 128;
    let bend = wave(u(120) + v(74)) + wave(u(71) - v(58));
    let churn = wave(u(31) + v(20) + bend / 4) + wave(u(21) - v(14));
    let rough = wave(u(11) + v(7) + churn / 3) + grain;
    // Keep distinct volcanic materials. The three rare faces represent
    // cooler basalt, a cinder field and a hotter, more fluid pool.
    let bias = match raw {
        0x14 => -106,
        0x15 => -53,
        0x16 => 16,
        _ => 0,
    };
    let depth = i32::from(amount) + bias + bend / 10 + churn / 13 + rough / 21;
    let cover = ((depth - 19) * 4).clamp(0, 255);
    if cover == 0 {
        return Sample::Empty;
    }
    let (stone, dist, split, dy) = plates(x + churn / 110, y + rough / 142, extent);
    let radius = if stone > 213 {
        5 + (stone - 213) / 4
    } else if stone < 35 {
        3 + stone / 13
    } else {
        0
    };
    let rock = radius * radius - dist - 1;
    let bank = 121 + (stone - 128) / 7 - depth;
    let phase = (u(123) - v(93) + bend / 6 + churn / 16) as u8;
    if bank >= 0 || rock >= 0 {
        let face = if bank >= 0 {
            bank < 15 + (stone % 9)
        } else {
            dy > radius / 3
        };
        let base = color(colors.basalt);
        let dark = color(colors.shadow);
        let rim = color(colors.rim);
        let mut c = if face {
            mix(
                dark,
                base,
                37 + stone / 4 + grain / 4 + wave(u(6) + churn / 4) / 5,
            )
        } else {
            mix(
                base,
                if dy > 0 { rim } else { dark },
                24 + stone / 9 + dy.abs() * 3 + rough / 5 + churn / 7,
            )
        };
        let seam = (35 - split).max(0);
        let glow = if bank >= 0 && seam > 0 && stone > 66 {
            c = mix(c, color(colors.molten), seam * 6);
            seam * 5
        } else if ((0..5).contains(&bank)) || (rock >= 0 && rock < radius * 2) {
            c = mix(c, color(colors.molten), 108);
            60
        } else if face {
            c = mix(c, color(colors.ember), 75);
            16
        } else {
            0
        };
        // The exposed substrate already carries the sight fringe.
        *ink = mix(*ink, shadow.map_or(c, |s| shade(c, s)), cover);
        Sample::Rock {
            phase,
            glow: (glow * cover / 255) as u8,
            fringe: shadow.is_some(),
        }
    } else {
        // Deflect streamlines around rock. The current is darkest just
        // under a ledge, with a bright crescent a few pixels downstream.
        let swirl = if radius > 0 {
            -dy * (120 + rock).max(0) / 55
        } else {
            0
        };
        let lip = (-bank).min(if radius > 0 { -rock / 3 } else { 255 });
        let heat = 119 + bias / 3 + bend / 10 + grain / 15 + churn / 19 - (31 - lip).max(0) * 2
            + (9 - (lip - 18).abs()).max(0) * 4;
        // A pool with no downhill direction has no net transport.
        // Vary the orientation of its slowly changing convection cells.
        if current.speed == 0 {
            current.angle = (bend / 9 + churn / 64 - 25) as u8;
        }
        let (vx, vy) = current.velocity();
        let speed = i32::from(current.speed).max(1);
        let bend_x = wave(u(98) - v(83) + churn / 12) / 33 + churn / 93 + rough / 220;
        let bend_y = wave(u(101) + v(114)) / 34 + wave(u(50) - v(65)) / 64 + rough / 210;
        let x_tex = current::coordinate(x, extent.0, bend_x + vy * swirl / (speed * 3));
        let y_tex = current::coordinate(y, extent.1, bend_y - vx * swirl / (speed * 3));
        let seed = hash(x / 56 + 29, y / 28 + 96);
        let dx = x % 56 - 11 - (seed * 31) % 34;
        let dy = y % 28 - 8 - (seed * 13) % 12;
        let vent = if dx.abs() <= 7 && dy.abs() <= 7 {
            ((dy + 8) * 16 + dx + 8) as u8
        } else {
            0
        };
        let flow = Flow {
            x: x_tex,
            y: y_tex,
            heat: heat.clamp(0, 255) as u8,
            current,
            vent,
            seed: seed as u8,
        };
        if shadow.is_some() {
            Sample::DimMelt(flow)
        } else {
            Sample::Melt(flow)
        }
    }
}

fn ramp(colors: Lava) -> [u32; 256] {
    let stops = [colors.ember, colors.molten, colors.amber, colors.gold].map(color);
    std::array::from_fn(|i| {
        let i = i as i32;
        let (a, t) = if i < 98 {
            (0, i * 255 / 98)
        } else if i < 181 {
            (1, (i - 98) * 255 / 83)
        } else {
            (2, (i - 181) * 255 / 74)
        };
        mix(stops[a], stops[a + 1], t)
    })
}

pub(super) struct Animation {
    ramp: [u32; 256],
    phase: current::Phase,
    tick: i32,
}

impl Animation {
    pub fn new(colors: Lava, tick: i32) -> Self {
        Self {
            ramp: ramp(colors),
            phase: current::Phase::new(tick),
            tick,
        }
    }

    #[inline]
    pub fn color(&self, flow: Flow) -> u32 {
        let ramp = &self.ramp;
        let (vx, vy) = flow.current.velocity();
        let heat = i32::from(flow.heat)
            + self
                .phase
                .temperature(flow.x, flow.y, flow.current.angle, (vx, vy));
        let mut c = ramp[heat.clamp(0, 255) as usize];
        let age = (self.tick + 2 * i32::from(flow.seed)) & 511;
        if age < 52 && flow.vent != 0 {
            let x = (i32::from(flow.vent & 15) - 8) * 4 - age * vx / 640;
            let y = (i32::from(flow.vent >> 4) - 8) * 6 - age * vy / 480;
            let r = x * x + y * y;
            let radius = 3 + age / 3;
            if age < 33 && r <= radius * radius {
                c = if r > (radius - 4).max(0).pow(2) || (x + 4).pow(2) + (y + 4).pow(2) < 12 {
                    ramp[247]
                } else {
                    ramp[(114 - y * 3).clamp(0, 200) as usize]
                };
            } else if age >= 33 && (r - radius * radius).abs() < 80 {
                c = mix(c, ramp[240], (52 - age) * 10);
            }
        }
        c
    }
}
