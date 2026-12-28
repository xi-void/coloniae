//! A logical desktop is fixed for the lifetime of a scene. It is independent
//! of the X11 window and never belongs to simulation or saved camera data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resolution {
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Resolution {
    #[cfg(test)]
    pub(crate) const fn full_hd_fixture() -> Self {
        Self { w: 1920, h: 1080 }
    }
    pub const VGA: Self = Self { w: 640, h: 480 };
    pub const ALL: [Self; 7] = [
        Self::VGA,
        Self { w: 800, h: 600 },
        Self { w: 1024, h: 768 },
        Self { w: 854, h: 480 },
        Self { w: 960, h: 540 },
        Self { w: 1280, h: 720 },
        Self { w: 1920, h: 1080 },
    ];
    pub fn size(self) -> (usize, usize) {
        (self.w as usize, self.h as usize)
    }
    pub fn center(self) -> (i32, i32) {
        (self.w / 2, self.h / 2)
    }
    pub fn contains(self, (x, y): (i32, i32)) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y)
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self::ALL[2]
    }
}

/// Keep pitch and bounds with the indexed pixels used by all drawing paths.
pub(super) struct Surface {
    #[cfg(test)]
    pub sprites: usize,
    pub grid: super::camera::Grid,
    pub size: Resolution,
    pub pixels: Vec<u8>,
    /// Premultiplied AARRGGBB. Alpha zero leaves the indexed pixel intact.
    pub ink: Vec<u32>,
    pub shadow: [u8; 4],
    pub coverage: Vec<u8>,
    pub trace: Option<Box<super::coverage::Trace>>,
    // While composing UI, nested watch views share the parent's immutable
    // distance field and visual timestamp, independent of their camera.
    pub watch: Option<(Option<std::rc::Rc<super::shoreline::Field>>, u32)>,
    pub face: super::ambient::Sample,
    pub surf: Vec<super::ambient::Sample>,
}
impl Surface {
    pub fn new(size: Resolution, color: u8) -> Self {
        Self {
            size,
            #[cfg(test)]
            sprites: 0,
            grid: Default::default(),
            coverage: Vec::new(),
            trace: None,
            surf: Vec::new(),
            face: Default::default(),
            watch: None,
            ink: Vec::new(),
            shadow: crate::assets::visual::shadow(),
            pixels: vec![color; (size.w * size.h) as usize],
        }
    }
    pub fn world(size: Resolution, extra: Option<[u8; 4]>) -> Self {
        let mut s = Self::new(size, 0);
        if let Some(shadow) = extra {
            s.shadow = shadow;
            s.ink.resize(s.len(), 0);
        }
        s
    }
    pub fn restore(&mut self, src: &Self) {
        self.pixels.copy_from_slice(&src.pixels);
        // A landscape without full-colour materials can still have an
        // RGBA desktop. Reuse its allocation between frames.
        if src.ink.is_empty() {
            self.ink.fill(0);
        } else {
            // The first passive helper can introduce color before the
            // desktop has drawn even once on an indexed landscape.
            self.ink.clone_from(&src.ink);
        }
        if let (Some(dst), Some(src)) = (&mut self.trace, &src.trace) {
            dst.hand = src.hand;
            dst.ids.copy_from_slice(&src.ids);
        }
    }
    pub fn shade_ink(&mut self, start: usize, len: usize) {
        if !self.ink.is_empty() {
            for c in &mut self.ink[start..start + len] {
                if *c != 0 {
                    *c = crate::assets::visual::shade(*c, self.shadow);
                }
            }
        }
    }
    pub fn layer(size: Resolution) -> Self {
        let mut s = Self::new(size, 0);
        s.coverage.resize(s.len(), 0);
        s
    }
    // A generated solid fill occludes the previous asset without supplying one.
    pub fn cover_solid(&mut self, start: usize, width: usize) {
        self.cover(start, width);
        if let Some(t) = &mut self.trace {
            t.ids[start..start + width].fill(0);
        }
    }
    pub fn cover(&mut self, start: usize, width: usize) {
        if !self.ink.is_empty() {
            self.ink[start..start + width].fill(0);
        }
        if !self.coverage.is_empty() {
            self.coverage[start..start + width].fill(1);
        }
    }
    pub fn stride(&self) -> usize {
        self.size.w as usize
    }
}
impl std::ops::Deref for Surface {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        &self.pixels
    }
}
impl std::ops::DerefMut for Surface {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.pixels
    }
}

#[cfg(test)]
impl PartialEq for Surface {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && self.pixels == other.pixels
            && self.ink == other.ink
            && self.coverage == other.coverage
    }
}
