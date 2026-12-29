use super::*;

pub(super) struct Texture {
    pub width: usize,
    pub height: usize,
    pixels: std::sync::Arc<Vec<u32>>,
}

#[inline]
fn lerp(a: u32, b: u32, t: u32) -> u32 {
    let v = 256 - t;
    let mask = 0x00ff00ff;
    let rb = ((a & mask) * v + (b & mask) * t) >> 8;
    let ag = ((a >> 8) & mask) * v + ((b >> 8) & mask) * t;
    (rb & mask) | (ag & !mask)
}

impl Texture {
    pub fn new(image: Image) -> Self {
        let pixels = image
            .rgba
            .into_iter()
            .map(|[r, g, b, a]| scale(u32::from_be_bytes([255, r, g, b]), a as u32))
            .collect();
        Self {
            width: image.w,
            height: image.h,
            pixels: std::sync::Arc::new(pixels),
        }
    }

    fn at(&self, x: usize, y: usize) -> u32 {
        self.pixels[y * self.width + x]
    }

    pub fn sample_clamped(&self, x: f32, y: f32) -> u32 {
        let x = x.clamp(0., (self.width - 1) as f32);
        let y = y.clamp(0., (self.height - 1) as f32);
        let (ix, iy) = (x as usize, y as usize);
        let next = (ix + 1).min(self.width - 1);
        let row = (iy + 1).min(self.height - 1);
        let u = (x.fract() * 256.) as u32;
        lerp(
            lerp(self.at(ix, iy), self.at(next, iy), u),
            lerp(self.at(ix, row), self.at(next, row), u),
            (y.fract() * 256.) as u32,
        )
    }

    // Fixed-point sampling keeps fine lattice crossings and one-pixel
    // blossom stems antialiased as they move between output pixels.
    #[inline]
    fn sample(&self, x: i32, y: i32) -> u32 {
        let (ix, iy) = (x >> 8, y >> 8);
        let (w, h) = (self.width as i32, self.height as i32);
        if ix < -1 || iy < -1 || ix >= w || iy >= h {
            return 0;
        }
        // Match GL_CLAMP_TO_BORDER. At a silhouette only the taps outside
        // the image are transparent, including for one-pixel-wide sprites.
        let [a, b, c, d] = if ix < 0 || iy < 0 || ix + 1 == w || iy + 1 == h {
            let tap = |u: i32, v: i32| {
                if (0..w).contains(&u) && (0..h).contains(&v) {
                    self.at(u as usize, v as usize)
                } else {
                    0
                }
            };
            [
                tap(ix, iy),
                tap(ix + 1, iy),
                tap(ix, iy + 1),
                tap(ix + 1, iy + 1),
            ]
        } else {
            let i = iy as usize * self.width + ix as usize;
            [
                self.pixels[i],
                self.pixels[i + 1],
                self.pixels[i + self.width],
                self.pixels[i + self.width + 1],
            ]
        };
        if a | b | c | d == 0 {
            return 0;
        }
        let t = x as u32 & 255;
        lerp(lerp(a, b, t), lerp(c, d, t), y as u32 & 255)
    }
}

pub(super) struct Sprite {
    tex: Texture,
    at: Point,
    left_edge: bool,
    motion: Motion,
    mask: Option<Texture>,
    // Per-column flex weights, in local space, rebuilt only on resize.
    flex: Vec<(f32, f32)>,
}

impl Sprite {
    pub fn new(
        tex: Texture,
        at: Point,
        left_edge: bool,
        motion: Motion,
        mask: Option<Texture>,
    ) -> io::Result<Self> {
        let within = |p: Point| (p[0] as usize) < tex.width && (p[1] as usize) < tex.height;
        let valid = match motion {
            Motion::Still => true,
            Motion::Sequence { frames, fps } => {
                frames > 0
                    && tex.width.is_multiple_of(frames as usize)
                    && (0.1..=60.).contains(&fps)
            }
            Motion::Rotor {
                pivot,
                seconds,
                projection,
                ..
            } => {
                within(pivot) && (1.0..=180.).contains(&seconds) && (0.5..=1.).contains(&projection)
            }
            Motion::Bend {
                root,
                amplitude,
                phase,
            } => {
                within(root)
                    && amplitude.iter().all(|n| n.unsigned_abs() <= 32)
                    && phase.is_finite()
            }
            Motion::Bob {
                amplitude,
                phase,
                flutter,
            } => {
                (0.0..=32.).contains(&amplitude)
                    && (0.0..=16.).contains(&flutter)
                    && phase.is_finite()
            }
        };
        if !valid
            || tex.width > 2048
            || tex.height > 2048
            || mask
                .as_ref()
                .is_some_and(|m| m.width > 4096 || m.height > 4096)
        {
            return Err(invalid("invalid sprite geometry or motion"));
        }
        Ok(Self {
            tex,
            at,
            left_edge,
            motion,
            mask,
            flex: Vec::new(),
        })
    }

    fn left(&self, v: View) -> f32 {
        if self.left_edge {
            self.at[0] as f32 * v.zoom
        } else {
            v.x(self.at[0] as f32)
        }
    }

    pub fn prepare(&mut self, v: View) {
        self.flex.clear();
        if let Motion::Bend { root, .. } = self.motion {
            let origin = self.left(v);
            let span = (root[0] as usize).max(self.tex.width - root[0] as usize) as f32;
            for x in 0..v.w {
                let u = ((x as f32 + 0.5 - origin) / v.zoom - 0.5 - root[0] as f32) / span;
                self.flex.push((u * u, (u * 9.).sin()));
            }
        }
    }

    pub fn accelerated(&self) -> bool {
        matches!(self.motion, Motion::Bend { .. } | Motion::Rotor { .. })
    }

    pub fn enqueue(&self, out: &mut Vec<Decal>, v: View, wind: &Wind) {
        use coloniae_gl_present::Transform;
        let at = [self.left(v), v.y(self.at[1] as f32)];
        let layer = |at, transform| Decal {
            pixels: self.tex.pixels.clone(),
            width: self.tex.width,
            at,
            zoom: v.zoom,
            transform,
        };
        match self.motion {
            Motion::Bend {
                root,
                amplitude,
                phase,
            } => {
                let (sway, tip) = wind.flex(phase);
                out.push(layer(
                    at,
                    Transform::Bend {
                        root: root.map(f32::from),
                        amplitude: amplitude.map(f32::from),
                        sway,
                        tip,
                    },
                ));
            }
            Motion::Rotor {
                pivot,
                seconds,
                projection,
                mask_at,
                offset,
                ..
            } => {
                let rotation = |shadow| Transform::Rotate {
                    pivot: pivot.map(f32::from),
                    angle: wind.angle(seconds),
                    projection,
                    shadow,
                };
                if let Some(mask) = &self.mask {
                    let shifted = [at[0] + v.y(offset[0] as f32), at[1] + v.y(offset[1] as f32)];
                    let receiver = [v.x(mask_at[0] as f32), v.y(mask_at[1] as f32)];
                    out.push(layer(
                        shifted,
                        rotation(Some((mask.pixels.clone(), mask.width, receiver))),
                    ));
                }
                out.push(layer(at, rotation(None)));
            }
            _ => unreachable!("only the supported suffix is queued"),
        }
    }

    pub fn draw(&self, dst: &mut [u32], v: View, wind: &Wind) {
        if let Motion::Rotor {
            pivot,
            seconds,
            projection,
            mask_at,
            offset,
            ..
        } = self.motion
        {
            let angle = wind.angle(seconds);
            let hub = [
                self.left(v) + v.y(pivot[0] as f32),
                v.y(self.at[1] as f32 + pivot[1] as f32),
            ];
            let rot = Rotation {
                pivot,
                hub,
                projection,
                angle,
            };
            if let Some(mask) = &self.mask {
                rot.paint(dst, v, &self.tex, Some((mask, mask_at, offset)));
            }
            rot.paint(dst, v, &self.tex, None);
            return;
        }
        let mut left = self.left(v);
        let mut top = v.y(self.at[1] as f32);
        let t = wind.t;
        let mut width = self.tex.width;
        let mut frame = 0;
        let mut bend = None;
        let mut ripple = 0.;
        let mut pad = 0.;
        match self.motion {
            Motion::Bob {
                amplitude,
                phase,
                flutter,
            } => {
                let bob = (t * (1.55 + 0.19 * phase.sin()) + phase).sin();
                top += v.zoom * amplitude * (bob + 0.17 * (2.5 * t + phase).cos());
                left += v.zoom * amplitude * 0.32 * (t * 1.1 + phase).sin();
                ripple = flutter * wind.strength * (2.2 * t + phase).sin();
                pad = ripple.abs() + 1.;
            }
            Motion::Sequence { frames, fps } => {
                width /= frames as usize;
                frame = (t * fps) as usize % frames as usize;
            }
            Motion::Bend {
                root,
                amplitude,
                phase,
            } => {
                let (sway, tip) = wind.flex(phase);
                bend = Some((root, amplitude, sway, tip));
                pad = amplitude[0].unsigned_abs().max(amplitude[1].unsigned_abs()) as f32 * 2. + 1.;
            }
            _ => {}
        }
        let x0 = (left - pad * v.zoom) as usize;
        let x1 = ((left + (width as f32 + pad) * v.zoom).ceil() as usize).min(v.w);
        let y0 = (top - pad * v.zoom) as usize;
        let y1 = ((top + (self.tex.height as f32 + pad) * v.zoom).ceil() as usize).min(v.h);
        let inv = 1. / v.zoom;
        for y in y0..y1 {
            let sy = (y as f32 + 0.5 - top) * inv - 0.5;
            let flutter = ripple * (sy * std::f32::consts::PI / self.tex.height as f32).sin();
            let vertical = bend.map_or(0., |(root, _, _, _)| {
                let span = (self.tex.height - root[1] as usize).max(root[1] as usize);
                ((sy - root[1] as f32) / span as f32).powi(2)
            });
            for x in x0..x1 {
                let mut sx = (x as f32 + 0.5 - left) * inv - 0.5;
                let mut row = sy;
                if let Some((_, amplitude, sway, tip)) = bend {
                    let (u, variation) = self.flex[x];
                    let local = sway * u.max(vertical * 0.52)
                        + tip * (0.17 * variation * u + 0.35 * vertical);
                    sx -= local * amplitude[0] as f32;
                    row -= local * amplitude[1] as f32;
                    if left == 0. {
                        sx = sx.max(0.)
                    }
                    if top == 0. {
                        row = row.max(0.)
                    }
                    if left + v.y(width as f32) >= v.w as f32 {
                        sx = sx.min(width as f32 - 1.)
                    }
                    if top + v.y(self.tex.height as f32) >= v.h as f32 {
                        row = row.min(self.tex.height as f32 - 1.)
                    }
                } else if ripple != 0. {
                    sx -= flutter * (1. - sx / width as f32);
                    row -= ripple * sx / width as f32;
                }
                let mut c = if !matches!(self.motion, Motion::Still | Motion::Sequence { .. }) {
                    self.tex.sample((sx * 256.) as i32, (row * 256.) as i32)
                } else {
                    if sx < -0.5
                        || row < -0.5
                        || sx >= width as f32 - 0.5
                        || row >= self.tex.height as f32 - 0.5
                    {
                        continue;
                    }
                    self.tex
                        .at(frame * width + (sx + 0.5) as usize, (row + 0.5) as usize)
                };
                if c == 0 {
                    continue;
                }
                if x * 100 < v.w * 53 {
                    let shade = v.shade(x);
                    let a = c >> 24;
                    c = (a << 24)
                        | (scale(c & 0xffffff, 255 - shade) + scale(0x101332, shade * a / 255));
                }
                let p = &mut dst[y * v.w + x];
                *p = over(c, *p);
            }
        }
    }
}

struct Rotation {
    pivot: Point,
    hub: [f32; 2],
    projection: f32,
    angle: f32,
}

impl Rotation {
    fn paint(
        &self,
        dst: &mut [u32],
        v: View,
        tex: &Texture,
        shadow: Option<(&Texture, Point, Point)>,
    ) {
        let (sin, cos) = self.angle.sin_cos();
        // P R(-theta) P^-1. The source is already projected, so zero
        // degrees is exactly the original assembly, including its eccentric rails.
        let dx = cos / v.zoom;
        let dy = -sin / (self.projection * v.zoom);
        let [cx, cy] = self.hub;
        let [px, py] = self.pivot.map(f32::from);
        let radius = (px.max(tex.width as f32 - px) / self.projection)
            .hypot(py.max(tex.height as f32 - py))
            * v.zoom;
        let (left, top, right, bottom, ox, oy) = match shadow {
            Some((mask, at, offset)) => {
                // Include the half-texel transparent border of the receiver.
                let l = v.x(at[0] as f32 - 0.5);
                let t = v.y(at[1] as f32 - 0.5);
                (
                    l,
                    t,
                    l + v.y(mask.width as f32 + 1.),
                    t + v.y(mask.height as f32 + 1.),
                    v.y(offset[0] as f32),
                    v.y(offset[1] as f32),
                )
            }
            None => (
                cx - radius * self.projection,
                cy - radius,
                cx + radius * self.projection,
                cy + radius,
                0.,
                0.,
            ),
        };
        let start = left as usize;
        for y in top as usize..(bottom.ceil() as usize).min(v.h) {
            let h = y as f32 + 0.5 - cy - oy;
            let w = start as f32 + 0.5 - cx - ox;
            let mut u = ((px - 0.5 + w * dx + h * sin * self.projection / v.zoom) * 65536.) as i64;
            let mut z = ((py - 0.5 + w * dy + h * dx) * 65536.) as i64;
            for x in start..(right.ceil() as usize).min(v.w) {
                let c = tex.sample((u >> 8) as i32, (z >> 8) as i32);
                u += (dx * 65536.) as i64;
                z += (dy * 65536.) as i64;
                if c == 0 {
                    continue;
                }
                let p = &mut dst[y * v.w + x];
                if let Some((mask, _, _)) = shadow {
                    let mx = ((x as f32 + 0.5 - left) / v.zoom - 1.) * 256.;
                    let my = ((y as f32 + 0.5 - top) / v.zoom - 1.) * 256.;
                    let alpha = (mask.sample(mx as i32, my as i32) >> 24) * (c >> 24) / 900;
                    *p = over(scale(0xff351f38, alpha), *p);
                } else {
                    *p = over(c, *p);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_preserves_last_texel_and_fades_only_outside_the_sprite() {
        let tex = Texture::new(Image {
            w: 2,
            h: 2,
            rgba: vec![
                [0, 0, 0, 0],
                [255, 0, 0, 255],
                [0, 255, 0, 255],
                [0, 0, 255, 255],
            ],
        });
        assert_eq!(tex.sample(256, 0), 0xffff0000);
        assert_eq!(tex.sample(0, 256), 0xff00ff00);
        assert_eq!(tex.sample(256, 256), 0xff0000ff);
        assert_eq!(tex.sample(384, 256), 0x7f00007f);
        let dot = Texture::new(Image {
            w: 1,
            h: 1,
            rgba: vec![[255, 255, 255, 255]],
        });
        assert_eq!(dot.sample(0, 0), u32::MAX);
        for i in [-128, 128] {
            assert_eq!(dot.sample(i, 0), 0x7f7f7f7f);
            assert_eq!(dot.sample(0, i), 0x7f7f7f7f);
        }
        assert_eq!(dot.sample(-256, 0), 0);
        assert_eq!(dot.sample(0, 256), 0);
    }
}
