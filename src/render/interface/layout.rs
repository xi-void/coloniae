//! One sampling grid for indexed interface composition, pointer input and
//! inverse pointer warps. Physical presentation is a separate host step.
use super::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiScale {
    #[default]
    Auto,
    Original,
    #[serde(rename = "75%")]
    Smaller,
    #[serde(rename = "100%")]
    Normal,
    #[serde(rename = "125%")]
    Large,
    #[serde(rename = "150%")]
    Largest,
}
impl UiScale {
    pub fn next(self) -> Self {
        use UiScale::*;
        match self {
            Auto => Original,
            Original => Smaller,
            Smaller => Normal,
            Normal => Large,
            Large => Largest,
            Largest => Auto,
        }
    }
    pub(super) fn label(self, art: &InterfaceArt) -> &[u8] {
        match self {
            Self::Auto => art.tr("settings.auto"),
            Self::Original => art.tr("settings.original"),
            Self::Smaller => b"75%",
            Self::Normal => b"100%",
            Self::Large => b"125%",
            Self::Largest => b"150%",
        }
    }
    pub(super) fn reference(self, world: Resolution, minimum: Point) -> Resolution {
        let lines = match self {
            Self::Original => return world,
            Self::Auto | Self::Normal => 480,
            Self::Smaller => 640,
            Self::Large => 384,
            Self::Largest => 320,
        };
        let h = lines
            .max(minimum.1)
            .max((minimum.0 * world.h + world.w - 1) / world.w);
        Resolution {
            w: (world.w * h + world.h / 2) / world.h,
            h,
        }
    }
}

fn sample(p: i32, from: i32, to: i32) -> i32 {
    ((2 * p + 1) * to).div_euclid(2 * from)
}
fn project((x, y): Point, from: Resolution, to: Resolution) -> Point {
    (sample(x, from.w, to.w), sample(y, from.h, to.h))
}

// Group by source pixels so the same mask test works for every scale.
const BLOCK: usize = 32;

pub(super) struct Layout {
    pub world: Resolution,
    pub reference: Resolution,
    pub scale: UiScale,
    layer: Option<RefCell<Surface>>,
    columns: Vec<usize>,
    block_edges: Vec<usize>,
    rows: Vec<usize>,
}
impl Layout {
    pub fn new(world: Resolution, reference: Resolution, scale: UiScale) -> Self {
        let layer = (reference != world).then(|| RefCell::new(Surface::layer(reference)));
        let axis = |src, dst| (0..dst).map(|p| sample(p, dst, src) as usize).collect();
        let columns: Vec<_> = axis(reference.w, world.w);
        // Each edge is the first output column sampling this source block.
        // Include the end sentinel even for a partial last block.
        let block_edges = (0..reference.w as usize)
            .step_by(BLOCK)
            .map(|x| columns.partition_point(|&col| col < x))
            .chain([columns.len()])
            .collect();
        Self {
            world,
            reference,
            scale,
            layer,
            columns,
            block_edges,
            rows: axis(reference.h, world.h),
        }
    }
    pub fn point(&self, p: Point) -> Point {
        project(p, self.world, self.reference)
    }
    pub fn screen(&self, p: Point) -> Point {
        project(p, self.reference, self.world)
    }
    // Bound a logical control by the actual output samples that pick it.
    pub(super) fn physical(&self, Rect(x, y, w, h): Rect) -> Rect {
        let edge = |axis: &[usize], p: i32| axis.partition_point(|&v| (v as i32) < p) as i32;
        let (left, top) = (edge(&self.columns, x), edge(&self.rows, y));
        Rect(
            left,
            top,
            edge(&self.columns, x + w) - left,
            edge(&self.rows, y + h) - top,
        )
    }
    pub fn paint(&self, dst: &mut Surface, draw: impl FnOnce(&mut Surface)) {
        let Some(layer) = &self.layer else {
            draw(dst);
            return;
        };
        let mut layer = layer.borrow_mut();
        layer.coverage.fill(0);
        if !dst.ink.is_empty() {
            let len = layer.len();
            layer.shadow = dst.shadow;
            layer.ink.resize(len, 0);
            layer.ink.fill(0);
        } else {
            layer.ink.clear();
        }
        // The hand is opaque in the colour mask but transparent to picking.
        // Distinguish untouched hits from an opaque fill with no asset (0).
        const THROUGH: u32 = u32::MAX;
        layer.trace = dst.trace.as_ref().map(|t| {
            let mut trace = t.blank(layer.len());
            trace.ids.fill(THROUGH);
            trace
        });
        layer.watch.clone_from(&dst.watch);
        draw(&mut layer);
        layer.watch = None;
        if let (Some(to), Some(from)) = (&mut dst.trace, &layer.trace) {
            to.hand = from.hand;
            for (row, &y) in to.ids.chunks_exact_mut(dst.size.w as usize).zip(&self.rows) {
                let start = y * layer.stride();
                for (id, &x) in row.iter_mut().zip(&self.columns) {
                    let hit = from.ids[start + x];
                    if hit != THROUGH {
                        *id = hit;
                    }
                }
            }
        }
        layer.trace = None;
        // Keep all 256 palette indices available. Skip long transparent
        // intervals without sampling or reducing the underlying world.
        self.copy_layer(dst.stride(), &mut dst.pixels, &layer.pixels, &layer);
        if !dst.ink.is_empty() {
            self.copy_layer(dst.stride(), &mut dst.ink, &layer.ink, &layer);
        }
    }

    fn copy_layer<T: Copy>(&self, pitch: usize, dest: &mut [T], source: &[T], layer: &Surface) {
        let stride = layer.stride();
        for (row, &y) in dest.chunks_exact_mut(pitch).zip(&self.rows) {
            let start = y * stride;
            let src = &source[start..start + stride];
            let mask = &layer.coverage[start..start + stride];
            for (block, edges) in mask.chunks(BLOCK).zip(self.block_edges.windows(2)) {
                if block == [0; BLOCK] {
                    continue;
                }
                let span = edges[0]..edges[1];
                let pixels = row[span.clone()].iter_mut().zip(&self.columns[span]);
                if block == [1; BLOCK] {
                    for (out, &i) in pixels {
                        *out = src[i];
                    }
                } else {
                    // Mixed coverage and the last partial block.
                    for (out, &i) in pixels {
                        if mask[i] != 0 {
                            *out = src[i];
                        }
                    }
                }
            }
        }
    }
}

impl Interface {
    pub fn set_ui_scale(&mut self, scale: UiScale) {
        self.layout.scale = scale;
        self.fit_ui(false);
    }
    pub fn ui_scale(&self) -> UiScale {
        self.layout.scale
    }
    pub fn theme_id(&self) -> &str {
        &self.art.theme.id
    }
    pub fn language(&self) -> crate::assets::Language {
        self.art.language
    }
    pub fn change_language(&mut self, art: InterfaceArt) {
        self.sakura = sakura::Hud::new(&art, &self.layout);
        self.art = art;
        for pane in &mut self.desktop.stack {
            if let Pane::Settings(w) = pane {
                w.panel.take();
                match w.view {
                    View::Help(i) => {
                        w.height = (33 + 14 * (self.art.help[i].len() as i32 + 1))
                            .min(self.size.h.max(480));
                        if !w.folded {
                            w.area.3 = w.height;
                        }
                        w.area.1 = w.area.1.min(self.size.h - w.area.3);
                    }
                    View::Document(i) => {
                        w.page = w
                            .page
                            .min(self.art.documents[i].len().saturating_sub(options::ROWS))
                    }
                    _ => {}
                }
            }
        }
    }

    /// Enlarge the reference canvas only while a large window requires it.
    /// No camera, replay or command data is consulted for a layout change.
    pub fn fit_ui(&mut self, diary: bool) {
        let mut minimum = if diary {
            (600, 440)
        } else if self.files.is_some() {
            (250, 340)
        } else {
            (0, 0)
        };
        for pane in &self.desktop.stack {
            let (w, h) = match pane {
                Pane::Context(m) => (m.area.2, m.height),
                Pane::Settings(w) => match w.view {
                    View::Trade => (640, 480),
                    View::Help(_) => (w.area.2, 480),
                    _ => (w.area.2, w.height),
                },
            };
            minimum = (minimum.0.max(w), minimum.1.max(h));
        }
        let world = self.layout.world;
        let size = self.layout.scale.reference(world, minimum);
        if self.size == size {
            return;
        }
        let shift = |p| project(p, self.size, size);
        self.mouse = self.mouse.map(shift);
        if let Some(Warp::Ui(p)) = &mut self.warp {
            *p = shift(*p);
        }
        for pane in &mut self.desktop.stack {
            let r = match pane {
                Pane::Context(m) => {
                    m.size = size;
                    m.restore = m.restore.map(shift);
                    if let Some(p) = m.focus.as_mut() {
                        p.0 -= m.area.0;
                        p.1 -= m.area.1;
                    }
                    &mut m.area
                }
                Pane::Settings(w) => {
                    if let View::Help(i) = w.view {
                        // A topic sized on a tall reference canvas can be
                        // taller than the new canvas after changing scale.
                        w.height = (33 + 14 * (self.art.help[i].len() as i32 + 1)).min(size.h);
                        if !w.folded {
                            w.area.3 = w.height;
                        }
                    }
                    if w.view == View::Trade {
                        w.area.2 = size.w - 8;
                        w.height = size.h - 8;
                        if !w.folded {
                            w.area.3 = w.height
                        }
                        if let Some(e) = &mut w.trade {
                            e.resize(w.area.2, w.height);
                        }
                    }
                    &mut w.area
                }
            };
            let (x, y) = shift(r.center());
            r.0 = (x - r.2 / 2).clamp(0, size.w - r.2);
            r.1 = (y - r.3 / 2).clamp(0, size.h - r.3);
            if let Pane::Context(m) = pane {
                if let Some(p) = m.focus.as_mut() {
                    p.0 += m.area.0;
                    p.1 += m.area.1;
                }
            }
        }
        self.files = self.files.take().map(|d| d.on_screen(size));
        self.desktop.size = size;
        self.desktop.cancel_press();
        self.panel_press = None;
        self.desktop.minimap.invalidate();
        self.layout = Layout::new(world, size, self.layout.scale);
        self.size = size;
        self.mask = paint::desktop_mask(&self.art, size);
        self.sakura = sakura::Hud::new(&self.art, &self.layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composition_matches_per_pixel_sampling_across_block_boundaries() {
        let reference = Resolution { w: 321, h: 5 };
        for width in [217, 320, 322, 723] {
            let world = Resolution { w: width, h: 9 };
            let layout = Layout::new(world, reference, UiScale::Auto);
            let mut dst = Surface::new(world, 77);
            // Exercise every index, then replace the old coverage with
            // empty, mixed and opaque blocks, including the last column.
            for solid in [true, false] {
                dst.fill(77);
                let covered = |x: i32, y: i32| solid || x == 320 || (x + y) % 96 < 49;
                layout.paint(&mut dst, |layer| {
                    for y in 0..reference.h {
                        for x in 0..reference.w {
                            let i = (y * reference.w + x) as usize;
                            layer[i] = i as u8;
                            if covered(x, y) {
                                layer.cover(i, 1);
                            }
                        }
                    }
                });
                for y in 0..world.h {
                    for x in 0..world.w {
                        let (u, v) = layout.point((x, y));
                        let expected = if covered(u, v) {
                            (v * reference.w + u) as u8
                        } else {
                            77
                        };
                        assert_eq!(dst[(y * world.w + x) as usize], expected);
                    }
                }
            }
        }
    }

    #[test]
    fn pixel_centers_match_hit_tests() {
        for world in Resolution::ALL {
            let mut scale = UiScale::Auto;
            for _ in 0..6 {
                let size = scale.reference(world, (0, 0));
                if scale == UiScale::Auto {
                    assert_eq!(size.h, 480)
                }
                let fit = scale.reference(world, (640, 480));
                assert!(fit.w >= 640 && fit.h >= 480);
                let layout = Layout::new(world, size, scale);
                for i in 0..4 {
                    let r = panel(size, i);
                    assert!(r.contains(layout.point(layout.screen(r.center()))));
                }
                let mut dst = Surface::new(world, 42);
                layout.paint(&mut dst, |layer| {
                    for i in 0..4 {
                        let Rect(x, y, w, h) = panel(size, i);
                        for j in y..y + h {
                            let start = (j * size.w + x) as usize;
                            layer.cover(start, w as usize);
                            layer[start..start + w as usize].fill(i as u8);
                        }
                    }
                });
                for y in world.h - 150..world.h {
                    for x in 0..world.w {
                        let p = layout.point((x, y));
                        let expected = (0..4).find(|&i| panel(size, i).contains(p)).unwrap_or(42);
                        assert_eq!(dst[(y * world.w + x) as usize], expected as u8);
                    }
                }
                scale = scale.next();
            }
        }
    }
}
