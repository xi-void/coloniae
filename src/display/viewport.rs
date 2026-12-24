//! The same sampling rule drives presentation, X11, minifb and pointer warps.
use super::{Resolution, Scaling};
pub type Point = (i32, i32);
type Size = (usize, usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Viewport {
    pub window: Size,
    source: Size,
    origin: Point,
    extent: Size,
}

// Sample the source pixel containing the destination pixel's centre.
fn sample(x: i32, from: usize, to: usize) -> i32 {
    ((2 * i64::from(x) + 1) * to as i64).div_euclid(2 * from as i64) as i32
}
impl Viewport {
    pub fn new(mode: Resolution, window: Size, scaling: Scaling) -> Self {
        let (w, h) = (window.0.max(1), window.1.max(1));
        let (sw, sh) = mode.size();
        let k = (w / sw).min(h / sh);
        let extent = match scaling {
            Scaling::Stretch => (w, h),
            Scaling::Integer if k > 0 => (k * sw, k * sh),
            _ => {
                // 854x480 is the nearest even VGA width to 16:9. Use its
                // nominal aspect for matching widescreen displays.
                let (a, b) = if sw == 854 { (16, 9) } else { (sw, sh) };
                if (w, h) == (sw, sh) {
                    (w, h)
                } else if w * b <= h * a {
                    (w, ((w * b + a / 2) / a).max(1))
                } else {
                    (((h * a + b / 2) / b).max(1), h)
                }
            }
        };
        Self {
            window: (w, h),
            source: (sw, sh),
            extent,
            origin: (((w - extent.0) / 2) as i32, ((h - extent.1) / 2) as i32),
        }
    }
    pub fn logical(self, p: Point) -> Option<Point> {
        let (x, y) = (p.0 - self.origin.0, p.1 - self.origin.1);
        ((x as usize) < self.extent.0 && (y as usize) < self.extent.1).then(|| self.unbounded(p))
    }
    // A drag started on the map continues across letterbox bars.
    pub fn unbounded(self, (x, y): Point) -> Point {
        (
            sample(x - self.origin.0, self.extent.0, self.source.0),
            sample(y - self.origin.1, self.extent.1, self.source.1),
        )
    }
    pub fn physical(self, (x, y): Point) -> Point {
        (
            self.origin.0 + sample(x, self.source.0, self.extent.0),
            self.origin.1 + sample(y, self.source.1, self.extent.1),
        )
    }
    pub fn center(self) -> Point {
        ((self.window.0 / 2) as i32, (self.window.1 / 2) as i32)
    }
}

#[derive(Default)]
pub(super) struct Presenter {
    view: Option<Viewport>,
    pixels: Vec<u32>,
    columns: Vec<usize>,
}
impl Presenter {
    pub(super) fn scale<'a>(&'a mut self, view: Viewport, src: &'a [u32]) -> &'a [u32] {
        let (sw, sh) = view.source;
        let (w, h) = view.window;
        let (tw, th) = view.extent;
        let (ox, oy) = view.origin;
        assert_eq!(src.len(), sw * sh);
        if view.source == view.window {
            return src;
        }
        if self.view != Some(view) {
            self.pixels.resize(w * h, 0);
            self.pixels.fill(0);
            self.columns.clear();
            self.columns
                .extend((0..tw).map(|x| sample(x as i32, tw, sw) as usize));
            self.view = Some(view);
        }
        let mut last = None;
        for y in 0..th {
            let from = sample(y as i32, th, sh) as usize;
            let at = (oy as usize + y) * w + ox as usize;
            if last == Some(from) {
                self.pixels.copy_within(at - w..at - w + tw, at);
            } else {
                let row = &src[sw * from..sw * (from + 1)];
                let out = &mut self.pixels[at..at + tw];
                if tw == sw {
                    out.copy_from_slice(row)
                } else if tw == sw * 2 {
                    for (dst, &p) in out.as_chunks_mut::<2>().0.iter_mut().zip(row) {
                        dst.fill(p)
                    }
                } else {
                    for (dst, &x) in out.iter_mut().zip(&self.columns) {
                        *dst = row[x]
                    }
                }
                last = Some(from);
            }
        }
        &self.pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Scaling::*;

    #[test]
    fn edges_bars_warps_and_sampling_share_one_transform() {
        let mut presenter = Presenter::default();
        for mode in Resolution::ALL {
            let (w, h) = mode.size();
            let src: Vec<u32> = (1..=(w * h) as u32).collect();
            let baseline = src.clone();
            for window in [
                (1280, 720),
                (1366, 768),
                (1920, 1080),
                (971, 797),
                (319, 241),
                (1, 1),
                (w, h),
            ] {
                for scale in [Sharp, Integer, Stretch] {
                    let v = Viewport::new(mode, window, scale);
                    let (x, y) = v.origin;
                    let (a, b) = v.extent;
                    assert!(a <= window.0 && b <= window.1);
                    assert!(
                        window.0 - a - 2 * x as usize <= 1 && window.1 - b - 2 * y as usize <= 1
                    );
                    if scale == Stretch {
                        assert_eq!(v.extent, window);
                    } else if scale == Integer && window.0 >= w && window.1 >= h {
                        let k = (window.0 / w).min(window.1 / h);
                        assert_eq!((a, b), (w * k, h * k));
                    } else if w != 854 {
                        assert!((a * h).abs_diff(w * b) <= w.max(h));
                    }
                    for p in [(x - 1, y), (x, y - 1), (x + a as i32, y), (x, y + b as i32)] {
                        assert_eq!(v.logical(p), None);
                    }
                    let out = presenter.scale(v, &src);
                    assert_eq!(out.len(), window.0 * window.1);
                    for i in [
                        0,
                        x as usize,
                        x as usize + a / 2,
                        x as usize + a - 1,
                        window.0 - 1,
                    ] {
                        for j in [
                            0,
                            y as usize,
                            y as usize + b / 2,
                            y as usize + b - 1,
                            window.1 - 1,
                        ] {
                            let p = v.logical((i as i32, j as i32));
                            assert_eq!(
                                out[j * window.0 + i],
                                p.map_or(0, |(u, v)| src[v as usize * w + u as usize])
                            );
                        }
                    }
                    // Every enlarged logical column and row owns its warp destination.
                    if a >= w && b >= h {
                        for i in 0..w as i32 {
                            for p in [(i, 0), (i, h as i32 - 1)] {
                                assert_eq!(v.logical(v.physical(p)), Some(p));
                            }
                        }
                        for j in 0..h as i32 {
                            for p in [(0, j), (w as i32 - 1, j)] {
                                assert_eq!(v.logical(v.physical(p)), Some(p));
                            }
                        }
                    }
                }
            }
            assert!(src == baseline);
        }
    }

    #[test]
    fn full_hd_wide_modes_have_no_bars_and_integer_pixels_are_exact() {
        let mut presenter = Presenter::default();
        for (i, scale) in [(3, Sharp), (4, Integer), (5, Sharp)] {
            let v = Viewport::new(Resolution::ALL[i], (1920, 1080), scale);
            assert_eq!(v.extent, v.window);
            let (w, h) = v.source;
            let source: Vec<u32> = (1..=(w * h) as u32).collect();
            let out = presenter.scale(v, &source);
            for (p, &value) in out.iter().enumerate() {
                let (x, y) = (p % 1920, p / 1920);
                if i == 4 {
                    assert_eq!(value, source[y / 2 * w + x / 2]);
                } else {
                    let (u, t) = v.logical((x as i32, y as i32)).unwrap();
                    assert_eq!(value, source[t as usize * w + u as usize]);
                }
            }
        }
        let v = Viewport::new(Resolution::VGA, (1920, 1080), Sharp);
        assert_eq!((v.origin, v.extent), ((240, 0), (1440, 1080)));
        let v = Viewport::new(Resolution::VGA, (1920, 1080), Integer);
        assert_eq!((v.origin, v.extent), ((320, 60), (1280, 960)));
    }
}
