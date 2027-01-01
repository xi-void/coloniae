//! Cosmetic scene in source-image coordinates. Sample at any host time, including
//! after a skipped frame. No simulation, I/O, random stream or delta integration.
use super::Resolution;
use crate::assets::visual::Directory;
use crate::assets::visual::{self, over, scale, Image};
use coloniae_gl_present::Decal;
use serde::Deserialize;
use std::{f64::consts::TAU, io, time::Duration};

mod sprite;
use sprite::{Sprite, Texture};

type Point = [i16; 2];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    schema: u8,
    background: String,
    #[serde(default)]
    layer: Vec<Layer>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Layer {
    Sprite {
        image: String,
        at: Point,
        #[serde(default)]
        left_edge: bool,
        #[serde(default)]
        motion: Motion,
    },
    Water {
        bands: Vec<[u16; 4]>,
    },
    Emitter {
        effect: Effect,
        at: Point,
        count: u8,
        period: f32,
        spread: u16,
    },
}

#[derive(Default, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Motion {
    #[default]
    Still,
    Rotor {
        pivot: Point,
        seconds: f32,
        projection: f32,
        shadow: String,
        mask_at: Point,
        offset: Point,
    },
    Bend {
        root: Point,
        amplitude: Point,
        phase: f32,
    },
    Bob {
        amplitude: f32,
        phase: f32,
        #[serde(default)]
        flutter: f32,
    },
    Sequence {
        frames: u8,
        fps: f32,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Effect {
    Petal,
    Smoke,
}

enum Paint {
    Sprite(Sprite),
    Water(Vec<[u16; 4]>),
    Emitter(Emitter),
}

struct Emitter {
    effect: Effect,
    at: Point,
    period: f32,
    spread: u16,
    count: u8,
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("menu scene: {message}"))
}

pub(crate) struct Scene {
    master: Texture,
    layers: Vec<Paint>,
    view: View,
    base: Vec<u32>,
    pub pixels: Vec<u32>,
    frozen: bool,
    pub decals: Vec<Decal>,
    split: usize,
}

#[derive(Clone, Copy, Default)]
struct View {
    w: usize,
    h: usize,
    zoom: f32,
    crop: f32,
}

impl View {
    fn new((w, h): (usize, usize), master: &Texture) -> Self {
        let zoom = (w as f32 / master.width as f32).max(h as f32 / master.height as f32);
        // Keep the mill and its entire swept disc on narrower desktops.
        let crop = (master.width as f32 - w as f32 / zoom).max(0.) * 0.97;
        Self { w, h, zoom, crop }
    }
    fn x(self, x: f32) -> f32 {
        (x - self.crop) * self.zoom
    }
    fn y(self, y: f32) -> f32 {
        y * self.zoom
    }
    fn shade(self, x: usize) -> u32 {
        (114. * (1. - x as f32 / (self.w as f32 * 0.53)).max(0.)) as u32
    }
}

struct Wind {
    t: f32,
    strength: f32,
    travel: f64,
}

impl Wind {
    fn at(time: Duration) -> Self {
        let t = time.as_secs_f64();
        // Analytic integral of the same two harmonics that drive branch
        // motion. Multiplying elapsed time by instant speed causes reversals.
        let slow = t * 0.39;
        let fast = t * 0.86;
        Self {
            t: t as f32,
            strength: (1. + 0.34 * slow.sin() + 0.16 * fast.sin()) as f32,
            travel: t + 0.085 * (1. - slow.cos()) / 0.39 + 0.04 * (1. - fast.cos()) / 0.86,
        }
    }
    fn flex(&self, phase: f32) -> (f32, f32) {
        let t = self.t;
        let sway =
            self.strength * (0.68 * (t * 1.18 + phase).sin() + 0.32 * (t * 1.77 + phase).sin());
        let tip = self.strength * (t * 1.18 + phase - 0.65).sin();
        (sway, tip)
    }
    fn angle(&self, seconds: f32) -> f32 {
        ((self.travel / seconds as f64).fract() * TAU) as f32
    }
}

impl Scene {
    pub fn load(root: &Directory) -> io::Result<Self> {
        let bytes = visual::read(root, "menu/scene.toml", 64 * 1024)?;
        let def: Definition =
            toml::from_str(std::str::from_utf8(&bytes).map_err(invalid)?).map_err(invalid)?;
        if def.schema != 1 || def.layer.len() > 64 {
            return Err(invalid("unsupported version or layer count"));
        }
        let mut budget = 8 * 1024 * 1024;
        let mut open = |name: &str| Image::open(root, name, &mut budget).map(Texture::new);
        let master = open(&def.background)?;
        if !(320..=4096).contains(&master.width) || !(240..=2160).contains(&master.height) {
            return Err(invalid("background size"));
        }
        let mut layers = Vec::new();
        let mut particles = 0;
        let mut water_area = 0;
        for layer in def.layer {
            layers.push(match layer {
                Layer::Sprite {
                    image,
                    at,
                    left_edge,
                    motion,
                } => {
                    let texture = open(&image)?;
                    let mask = if let Motion::Rotor { shadow, .. } = &motion {
                        Some(open(shadow)?)
                    } else {
                        None
                    };
                    Paint::Sprite(Sprite::new(texture, at, left_edge, motion, mask)?)
                }
                Layer::Emitter {
                    effect,
                    at,
                    count,
                    period,
                    spread,
                } => {
                    particles += usize::from(count);
                    if particles > 128 || !(1.0..=180.).contains(&period) {
                        return Err(invalid("particle limit or period"));
                    }
                    Paint::Emitter(Emitter {
                        effect,
                        at,
                        count,
                        period,
                        spread,
                    })
                }
                Layer::Water { bands } => {
                    for &[x, y, w, h] in &bands {
                        water_area += usize::from(w) * usize::from(h);
                        if usize::from(x) + usize::from(w) > master.width
                            || usize::from(y) + usize::from(h) > master.height
                            || water_area > 2_000_000
                        {
                            return Err(invalid("water bands"));
                        }
                    }
                    Paint::Water(bands)
                }
            });
        }
        // Preserve painter order even in third-party scenes. Only the
        // contiguous supported foreground can be deferred to the GPU.
        let split = layers
            .iter()
            .rposition(|p| !matches!(p, Paint::Sprite(s) if s.accelerated()))
            .map_or(0, |i| i + 1);
        Ok(Self {
            split,
            decals: Vec::with_capacity((layers.len() - split) * 2 + 1),
            master,
            layers,
            view: View::default(),
            base: Vec::new(),
            pixels: Vec::new(),
            frozen: false,
        })
    }

    fn resize(&mut self, size: (usize, usize)) {
        let view = View::new(size, &self.master);
        self.view = view;
        self.frozen = false;
        self.base.resize(view.w * view.h, 0);
        self.pixels.resize(self.base.len(), 0);
        for (y, row) in self.base.chunks_exact_mut(view.w).enumerate() {
            let sy = (y as f32 + 0.5) / view.zoom - 0.5;
            for (x, pixel) in row.iter_mut().enumerate() {
                let sx = view.crop + (x as f32 + 0.5) / view.zoom - 0.5;
                let c = self.master.sample_clamped(sx, sy);
                let shade = view.shade(x);
                *pixel = scale(c, 255 - shade) + scale(0xff101332, shade);
            }
        }
        for layer in &mut self.layers {
            if let Paint::Sprite(sprite) = layer {
                sprite.prepare(view);
            }
        }
    }

    pub fn draw(&mut self, size: Resolution, time: Duration, animated: bool, gpu: bool) {
        self.decals.clear();
        if (self.view.w, self.view.h) != size.size() {
            self.resize(size.size());
        }
        if self.frozen {
            if !animated {
                self.pixels.copy_from_slice(&self.base);
                return;
            }
            self.resize(size.size());
        }
        self.pixels.copy_from_slice(&self.base);
        let wind = Wind::at(if animated { time } else { Duration::ZERO });
        let split = if gpu && animated {
            self.split
        } else {
            self.layers.len()
        };
        for layer in &self.layers[..split] {
            match layer {
                Paint::Sprite(s) => s.draw(&mut self.pixels, self.view, &wind),
                Paint::Water(bands) if animated => {
                    water(&mut self.pixels, &self.base, self.view, bands, &wind)
                }
                Paint::Emitter(e) if animated => e.draw(&mut self.pixels, self.view, &wind),
                _ => {}
            }
        }
        for layer in &self.layers[split..] {
            if let Paint::Sprite(s) = layer {
                s.enqueue(&mut self.decals, self.view, &wind);
            }
        }
        if !animated {
            self.frozen = true;
            self.base.copy_from_slice(&self.pixels);
        }
    }
}

// Short independent wave fronts along water-only strips. Interpolate horizontally
// within the cached plate so a moving glint cannot pull a pier or rock with it.
fn water(dst: &mut [u32], base: &[u32], v: View, bands: &[[u16; 4]], wind: &Wind) {
    for &[x, y, w, h] in bands {
        let left = v.x(x as f32).max(1.) as usize;
        let right = (v.x(x as f32 + w as f32) as usize).min(v.w - 1);
        for row in v.y(y as f32) as usize..(v.y(y as f32 + h as f32) as usize).min(v.h) {
            let height = row as f32 / v.zoom;
            let phase = height * 0.71 + wind.t * 1.6;
            let mut start = left;
            while start < right {
                let end = (start + 44).min(right);
                let wave = (phase + 0.029 * start as f32).sin();
                let offset = if wave < 0. { -1 } else { 1 };
                let alpha = (wave.abs() * 176.) as u32;
                let glow = ((height * 2.7 + wind.t * 2.1 + start as f32 * 0.015)
                    .sin()
                    .max(0.)
                    .powi(4)
                    * 64.) as u32;
                for i in row * v.w + start..row * v.w + end {
                    let p = base[i];
                    let q = base[i.wrapping_add_signed(offset)];
                    if (p | q) & 0x800000 != 0 || (p | q) & 0x008000 != 0 {
                        let c = scale(p, 255 - alpha) + scale(q, alpha);
                        dst[i] = if p & 0x800000 != 0 && glow > 0 {
                            scale(c, 255 - glow) + scale(0xffffead0, glow)
                        } else {
                            c
                        };
                    }
                }
                start = end;
            }
        }
    }
}

impl Emitter {
    fn draw(&self, dst: &mut [u32], v: View, wind: &Wind) {
        for i in 0..self.count {
            let seed = i as f32 * 2.39996 + self.at[0] as f32;
            let cycle = wind.t / (self.period * (1. + 0.14 * seed.cos())) + seed.sin();
            let age = cycle.rem_euclid(1.);
            let fade = (age * 9.).min(1.).min((1. - age) * 5.);
            let origin = self.at[0] as f32
                + self.spread as f32 * (0.5 + 0.49 * (seed + cycle.floor() * 3.7).sin());
            let (x, y, rx, ry, tint, alpha) = match self.effect {
                Effect::Petal => {
                    let turn = (seed + wind.t * 2.7).sin();
                    let drift = age * (90. + 24. * seed.sin())
                        + wind.strength * 11. * (wind.t * 1.3 + seed).sin();
                    (
                        origin - drift,
                        age * (300. + 170. * seed.cos()) + 8. * (seed + wind.t).sin(),
                        2.3 + 1.6 * turn,
                        2. + seed.cos(),
                        0xffffafbb,
                        235.,
                    )
                }
                Effect::Smoke => {
                    let radius = 2. + age * 9.;
                    (
                        origin - age * (19. + 7. * wind.strength + 4. * (wind.t + seed).sin()),
                        -age * 65.,
                        radius,
                        radius * 1.5,
                        0xffffdec5,
                        40.,
                    )
                }
            };
            let (x, y) = (v.x(x), v.y(y + self.at[1] as f32));
            let (rx, ry) = ((rx * v.zoom).max(1.), (ry * v.zoom).max(1.));
            for py in (y - ry) as usize..((y + ry).ceil() as usize).min(v.h) {
                for px in (x - rx) as usize..((x + rx).ceil() as usize).min(v.w) {
                    let u = (px as f32 - x) / rx;
                    let z = (py as f32 - y) / ry;
                    let a = ((1. - u * u - z * z) * fade * alpha).max(0.) as u32;
                    let pixel = &mut dst[py * v.w + px];
                    *pixel = over(scale(tint, a), *pixel);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wind_is_bounded_and_turns_forward_across_phase_zero() {
        let mut last = 0.;
        let mut turns = 0;
        for frame in 1..=60 * 180 {
            let wind = Wind::at(Duration::from_secs_f64(frame as f64 / 60.));
            let angle = wind.angle(15.);
            let step = (angle - last).rem_euclid(std::f32::consts::TAU);
            assert!((0.006..0.008).contains(&step));
            turns += u32::from(angle < last);
            last = angle;
        }
        assert_eq!(turns, 12);
    }

    #[test]
    fn order_occlusion_and_horizontal_strip_frames() {
        let make = |motion| {
            Sprite::new(
                Texture::new(Image {
                    w: 2,
                    h: 1,
                    rgba: vec![[255, 0, 0, 255], [0, 255, 0, 255]],
                }),
                [2, 0],
                false,
                motion,
                None,
            )
            .unwrap()
        };
        let strip = make(Motion::Sequence { frames: 2, fps: 2. });
        let view = View {
            w: 3,
            h: 1,
            zoom: 1.,
            crop: 0.,
        };
        let mut pixels = [0xff0000ff; 3];
        for (ms, expected) in [(0, 0xffff0000), (500, 0xff00ff00), (1000, 0xffff0000)] {
            strip.draw(&mut pixels, view, &Wind::at(Duration::from_millis(ms)));
            assert_eq!(pixels, [0xff0000ff, 0xff0000ff, expected])
        }
    }

    #[test]
    fn all_requested_crops_preserve_the_mill() {
        let master = Texture::new(Image {
            w: 1672,
            h: 941,
            rgba: vec![],
        });
        for size in Resolution::ALL {
            let view = View::new(size.size(), &master);
            assert!(view.x(1430. - 221.) > 0.);
            assert!(view.x(1430. + 221.) < view.w as f32);
            assert!(view.y(314. - 234.) > 0.);
        }
    }
}
