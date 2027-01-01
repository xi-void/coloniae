//! CPU and GL share premultiplied AARRGGBB. Keep straight samples through
//! the filter, weighting RGB by coverage before rounding to eight bits.
use super::{invalid, read, Resource, Result, Strip, HEIGHT, MAX_INPUT, WIDTH};
use crate::assets::visual::Directory;
use crate::render::Zoom;
use std::io::Cursor;

pub(crate) struct Level {
    pub pixels: Vec<u32>,
    /// Optional team coverage in A, untinted premultiplied contribution in RGB.
    pub mask: Vec<u32>,
    pub w: usize,
    pub anchor: [i32; 2],
}

impl Level {
    pub fn tinted(&self, index: usize, rgb: u32) -> u32 {
        let m = self.mask[index];
        (self.pixels[index] & 0xff000000) | ((m & 0xffffff) + scale(rgb & 0xffffff, m >> 24))
    }
}

pub(crate) struct Texture {
    pub origin: super::Origin,
    pub image: String,
    pub span: usize,
    pub levels: Vec<Level>,
    pub light: [u8; 3],
}

#[inline]
pub(crate) fn mul(c: u32, a: u32) -> u32 {
    // Two independent 8-bit components separated by a guard byte.
    let x = c * a + 0x0080_0080;
    ((x + ((x >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff
}

#[inline]
pub(crate) fn scale(c: u32, a: u32) -> u32 {
    mul(c & 0x00ff_00ff, a) | (mul((c >> 8) & 0x00ff_00ff, a) << 8)
}

#[inline]
pub(crate) fn over(src: u32, dst: u32) -> u32 {
    src + scale(dst, 255 - (src >> 24))
}

#[inline]
pub(crate) fn shade(c: u32, [r, g, b, a]: [u8; 4]) -> u32 {
    let tint = u32::from_be_bytes([255, r, g, b]);
    let a = u32::from(a);
    // Tint only the covered portion. The exposed background still uses
    // the installed shadow lookup, including cycling water.
    let rgb = scale(c, 255 - a) + scale(scale(tint, c >> 24), a);
    (c & 0xff000000) | (rgb & 0xffffff)
}

pub(crate) struct Image {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<[u8; 4]>,
}

impl Image {
    pub fn open(root: &Directory, name: &str, budget: &mut usize) -> Result<Self> {
        Self::decode(root, name, budget, None)
    }

    pub(super) fn atlas(root: &Directory, name: &str, w: usize, h: usize) -> Result<Self> {
        Self::decode(root, name, &mut (w * h), Some((w, h)))
            .map_err(|e| invalid(format!("{name}: {e}")))
    }

    fn decode(
        root: &Directory,
        name: &str,
        budget: &mut usize,
        atlas: Option<(usize, usize)>,
    ) -> Result<Self> {
        if !name.ends_with(".png") {
            return Err(invalid("unsupported image format, expected .png"));
        }
        let bytes = read(root, name, MAX_INPUT)?;
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_limits(png::Limits {
            bytes: 48 * 1024 * 1024,
        });
        decoder.set_ignore_text_chunk(true);
        decoder.set_ignore_iccp_chunk(true);
        decoder.set_transformations(png::Transformations::EXPAND);
        let error = |e| invalid(format!("invalid PNG: {e}"));
        let mut reader = decoder.read_info().map_err(error)?;
        let info = reader.info();
        let (w, h) = (info.width as usize, info.height as usize);
        if w > 16384 || h > 8192 || info.animation_control.is_some() {
            return Err(invalid("invalid dimensions or APNG"));
        }
        if let Some((width, height)) = atlas {
            if (w, h) != (width, height)
                || info.color_type != png::ColorType::Rgba
                || info.bit_depth != png::BitDepth::Eight
            {
                return Err(invalid(format!(
                    "expected {width}x{height} 8-bit RGBA atlas"
                )));
            }
        }
        *budget = budget
            .checked_sub(w * h)
            .ok_or_else(|| invalid("pack exceeds decoded pixel budget"))?;
        let stride = match reader.output_color_type() {
            (png::ColorType::Rgb, png::BitDepth::Eight) => 3,
            (png::ColorType::Rgba, png::BitDepth::Eight) => 4,
            _ => return Err(invalid("expected 8-bit RGB, RGBA or indexed PNG")),
        };
        let mut data = vec![0; w * h * stride];
        reader.next_frame(&mut data).map_err(error)?;
        reader.finish().map_err(error)?;
        let rgba = data
            .chunks_exact(stride)
            .map(|p| [p[0], p[1], p[2], *p.get(3).unwrap_or(&255)])
            .collect();
        Ok(Self { w, h, rgba })
    }

    // Exact rectangular coverage in integer coordinates. The footprint is
    // clamped to this cell, including the last row of a non-integral master.
    pub(crate) fn level(
        &self,
        cell: [usize; 4],
        size: [usize; 2],
        anchor: [i32; 2],
        mask: Option<&Self>,
    ) -> Level {
        let [left, top, sw, sh] = cell;
        let [w, h] = size;
        let mut level = Level {
            w,
            anchor,
            pixels: Vec::with_capacity(w * h),
            mask: Vec::with_capacity(if mask.is_some() { w * h } else { 0 }),
        };
        let area = (sw * sh) as u64;
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0u64; 8];
                for sy in y * sh / h..((y + 1) * sh).div_ceil(h) {
                    let wy = ((sy + 1) * h).min((y + 1) * sh) - (sy * h).max(y * sh);
                    for sx in x * sw / w..((x + 1) * sw).div_ceil(w) {
                        let wx = ((sx + 1) * w).min((x + 1) * sw) - (sx * w).max(x * sw);
                        let i = (top + sy) * self.w + left + sx;
                        let p = self.rgba[i];
                        let weight = (wx * wy) as u64 * u64::from(p[3]);
                        for k in 0..3 {
                            sum[k] += weight * u64::from(p[k]);
                        }
                        sum[3] += weight;
                        if let Some(m) = mask {
                            let [red, _, _, alpha] = m.rgba[i];
                            // Separate the two contributions before downsampling.
                            // Tinting the average would dye unmarked neighbours.
                            let coverage = u64::from(red) * u64::from(alpha);
                            sum[4] += weight * coverage;
                            for k in 0..3 {
                                sum[5 + k] += weight * (255 * 255 - coverage) * u64::from(p[k]);
                            }
                        }
                    }
                }
                let rounded = |n, d| ((n + d / 2) / d) as u8;
                let channel = |i: usize| rounded(sum[i], area * 255);
                let a = rounded(sum[3], area);
                level
                    .pixels
                    .push(u32::from_be_bytes([a, channel(0), channel(1), channel(2)]));
                if mask.is_some() {
                    let denom = area * 255 * 255;
                    let team = rounded(sum[4], denom);
                    // Bound rounding at half coverage so the packed add cannot carry.
                    let keep = |k: usize| rounded(sum[5 + k], denom * 255).min(a - team);
                    level
                        .mask
                        .push(u32::from_be_bytes([team, keep(0), keep(1), keep(2)]));
                }
            }
        }
        level
    }

    pub(super) fn frames(
        &self,
        r: &Resource,
        mask: Option<&Self>,
        budget: &mut usize,
    ) -> Result<Strip> {
        if !self.w.is_multiple_of(r.frames) || !self.h.is_multiple_of(r.variants) {
            return Err(invalid("expected equally sized frames and variants"));
        }
        let (sw, sh) = (self.w / r.frames, self.h / r.variants);
        if mask.is_some_and(|m| (m.w, m.h) != (self.w, self.h)) {
            return Err(invalid("player mask dimensions must match sprite"));
        }
        let [w, h] = match (r.size, r.density) {
            (Some(size), None) => size,
            (None, None) => [sw, sh],
            (None, Some(d)) if d > 0 && sw.is_multiple_of(d) && sh.is_multiple_of(d) => {
                [sw / d, sh / d]
            }
            _ => {
                return Err(invalid(
                    "give a logical size or a positive integral density",
                ))
            }
        };
        if !(1..=96).contains(&w) || !(1..=96).contains(&h) || r.light.is_some() {
            return Err(invalid(
                "expected 1–96 logical pixels per axis and no terrain lighting",
            ));
        }
        let [ax, ay] = r.anchor.ok_or_else(|| invalid("missing sprite anchor"))?;
        if !(-16..=96).contains(&ax)
            || !(-16..=112).contains(&ay)
            || w as i32 - ax > 96
            || h as i32 - ay > 56
        {
            return Err(invalid("sprite anchor exceeds projected culling margins"));
        }
        let mut cells = Vec::new();
        for row in 0..r.variants {
            for frame in 0..r.frames {
                let mut levels = Vec::new();
                for zoom in Zoom::ALL {
                    let scale = |v: i32| (v * i32::from(u16::from(zoom)) + 50).div_euclid(100);
                    let size = [w, h].map(|v| scale(v as i32).max(1) as usize);
                    let samples = size[0] * size[1] * if mask.is_some() { 2 } else { 1 };
                    *budget = budget
                        .checked_sub(samples)
                        .ok_or_else(|| invalid("pack exceeds compiled sprite budget"))?;
                    levels.push(self.level(
                        [frame * sw, row * sh, sw, sh],
                        size,
                        [scale(ax), scale(ay)],
                        mask,
                    ));
                }
                if levels[3].pixels.iter().all(|&c| c == 0) {
                    return Err(invalid(format!("missing visible pixels in frame {frame}")));
                }
                cells.push(levels);
            }
        }
        Ok(Strip {
            image: r.image.clone(),
            origin: r.origin,
            frames: r.frames,
            variants: r.variants,
            embedded_shadow: r.embedded_shadow,
            cells,
        })
    }

    pub(super) fn terrain(&self, r: &Resource, light: [u8; 3]) -> Result<Texture> {
        let d = r.density.unwrap_or(1);
        let span = r.span.unwrap_or(1);
        if !matches!(span, 1 | 2 | 4) || !(1..=8).contains(&d) {
            return Err(invalid("expected terrain span 1, 2 or 4 and density 1–8"));
        }
        let [width, height] = [WIDTH, HEIGHT].map(|v| v * span);
        if self.w != width * d || self.h != height * d * r.variants {
            return Err(invalid(
                "terrain dimensions must be 224 × 112 per variant times span and density",
            ));
        }
        let mut levels = Vec::new();
        for z in Zoom::ALL {
            let [w, h] = [width, height].map(|v| v * usize::from(u16::from(z)) / 100);
            let mut rows = (0..r.variants).map(|i| {
                self.level(
                    [0, i * height * d, self.w, height * d],
                    [w, h],
                    [0, 0],
                    None,
                )
            });
            let mut level = rows.next().unwrap();
            // Periodic broad patches, precomputed in texture space. Adjacent
            // faces never pick unrelated samples at a shared map coordinate.
            for (i, other) in rows.enumerate() {
                for (j, (c, v)) in level.pixels.iter_mut().zip(other.pixels).enumerate() {
                    let x = (j % w) as f64 * std::f64::consts::TAU / w as f64;
                    let y = (j / w) as f64 * std::f64::consts::TAU / h as f64;
                    let wave = (x * 2. + y + i as f64).sin()
                        + (x - y * 3.).cos()
                        + 0.55 * (5. * x + 4. * y).sin();
                    let a = ((wave + 1. - i as f64 * 0.55) * 114.).clamp(0., 255.) as u32;
                    *c = scale(*c, 255 - a) + scale(v, a);
                }
            }
            levels.push(level);
        }
        Ok(Texture {
            image: r.image.clone(),
            origin: r.origin,
            span,
            levels,
            light,
        })
    }
}
