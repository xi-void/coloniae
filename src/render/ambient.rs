//! One tagged eight-byte terrain cache shared by surf and lava. No tag
//! survives a repaint. Overlapping damage strips only prepare fresh faces.
use super::{lava, shoreline, Camera, Clip, Surface, STEP_X, STEP_Y};
use crate::assets::visual::{scale, shade, Coast, Lava, Pack};
use crate::world::World;

#[inline]
pub(super) fn color([r, g, b]: [u8; 3]) -> u32 {
    u32::from_be_bytes([255, r, g, b])
}
#[inline]
pub(super) fn mix(a: u32, b: u32, k: i32) -> u32 {
    let k = k.clamp(0, 255) as u32;
    scale(a, 255 - k) + scale(b, k)
}

pub(super) fn hash(x: i32, y: i32) -> i32 {
    let n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x68bc21eb);
    let n = (n ^ (n >> 15)).wrapping_mul(0x85ebca6b);
    (n >> 24) as i32
}

pub(super) fn wave(phase: i32) -> i32 {
    // Smooth periodic crest, -128..128.
    let x = 128 - (phase & 255);
    x * (128 - x.abs()) / 32
}

#[derive(Clone, Copy, Default)]
pub(super) enum Sample {
    #[default]
    Empty,
    Face {
        raw: u8,
        fringe: bool,
        amount: u8,
        current: lava::gradient::Current,
    },
    Water(shoreline::Wave),
    DimWater(shoreline::Wave),
    Melt(lava::Flow),
    DimMelt(lava::Flow),
    Rock {
        phase: u8,
        glow: u8,
        fringe: bool,
    },
}

const _: () = assert!(size_of::<Sample>() == 8);

impl Sample {
    pub fn face(raw: u8, fringe: bool) -> Self {
        Self::Face {
            raw,
            fringe,
            amount: 0,
            current: Default::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Colors {
    pub coast: Option<Coast>,
    pub lava: Option<Lava>,
}

impl Colors {
    pub fn from_pack(pack: Option<&Pack>) -> Self {
        Self {
            coast: pack.and_then(|p| p.coast),
            lava: pack.and_then(|p| p.lava),
        }
    }

    pub fn active(self) -> bool {
        self.coast.is_some() || self.lava.is_some()
    }

    pub fn prepare(
        self,
        dst: &mut Surface,
        camera: Camera,
        clip: Clip,
        world: &World,
        shore: Option<&shoreline::Field>,
    ) {
        let ((ox, oy), grid) = camera.viewport();
        let stride = dst.stride();
        let extent = (world.width() * STEP_X, world.height() * STEP_Y);
        for sy in clip.top..clip.bottom {
            let y = (oy + grid.source((0, sy)).1).rem_euclid(extent.1);
            for sx in clip.left..clip.right {
                let idx = sy as usize * stride + sx as usize;
                let sample = &mut dst.surf[idx];
                let Sample::Face {
                    raw,
                    fringe,
                    amount,
                    current,
                } = *sample
                else {
                    continue;
                };
                *sample = Sample::Empty;
                let x = (ox + grid.source((sx, sy)).0).rem_euclid(extent.0);
                if let Some((field, coast)) = shore.zip(self.coast) {
                    if let Some(w) =
                        field.prepare(x, y, shoreline::water(raw), &mut dst.ink[idx], coast)
                    {
                        if w.shore() {
                            if let Some(t) = &mut dst.trace {
                                t.shore(idx);
                            }
                        }
                        *sample = if fringe {
                            Sample::DimWater(w)
                        } else {
                            Sample::Water(w)
                        };
                        continue;
                    }
                }
                if let Some(colors) = self.lava.filter(|_| amount > 0) {
                    *sample = lava::prepare(
                        (x, y),
                        extent,
                        raw,
                        (amount, current),
                        fringe.then_some(dst.shadow),
                        &mut dst.ink[idx],
                        colors,
                    );
                }
            }
        }
    }
}

pub(super) fn animate(dst: &mut Surface, terrain: &Surface, colors: Colors, frame: u32) {
    let tick = (frame & 511) as i32;
    let ramp = colors.lava.map(lava::ramp);
    for (p, s) in dst.ink.iter_mut().zip(&terrain.surf) {
        let (c, fringe) = match *s {
            Sample::Empty | Sample::Face { .. } => continue,
            Sample::Water(w) => (w.animate(*p, colors.coast.unwrap(), tick), false),
            Sample::DimWater(w) => (w.animate(*p, colors.coast.unwrap(), tick), true),
            Sample::Melt(flow) => (flow.animate(ramp.as_ref().unwrap(), tick), false),
            Sample::DimMelt(flow) => (flow.animate(ramp.as_ref().unwrap(), tick), true),
            Sample::Rock {
                phase,
                glow,
                fringe,
            } => {
                let light = wave(tick + i32::from(phase));
                let bright = color(colors.lava.unwrap().gold);
                let highlight = if fringe {
                    shade(bright, dst.shadow)
                } else {
                    bright
                };
                *p = mix(*p, highlight, i32::from(glow) * (132 + light) / 260);
                continue;
            }
        };
        *p = if fringe { shade(c, dst.shadow) } else { c };
    }
}
