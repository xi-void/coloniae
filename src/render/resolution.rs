//! A logical desktop is fixed for the lifetime of a scene. It is independent
//! of the X11 window and never belongs to simulation or saved camera data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resolution {
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Resolution {
    // Exercise native-size drawing without adding a player setting.
    #[cfg(test)]
    pub(crate) const fn full_hd_fixture() -> Self {
        Self { w: 1920, h: 1080 }
    }
    pub const VGA: Self = Self { w: 640, h: 480 };
    pub const ALL: [Self; 6] = [
        Self::VGA,
        Self { w: 800, h: 600 },
        Self { w: 1024, h: 768 },
        Self { w: 854, h: 480 },
        Self { w: 960, h: 540 },
        Self { w: 1280, h: 720 },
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
#[derive(PartialEq)]
pub(super) struct Surface {
    pub size: Resolution,
    pixels: Vec<u8>,
}
impl Surface {
    pub fn new(size: Resolution, color: u8) -> Self {
        Self {
            size,
            pixels: vec![color; (size.w * size.h) as usize],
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
