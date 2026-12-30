//! Window portraits use the immutable national building, without the
//! animation, doorway or ground anchor used by the world renderer.
use super::*;
use crate::{
    assets::Span,
    render::{blit_runs, Zoom},
};

fn bounds(spans: &[Span]) -> Option<Rect> {
    let mut visible = spans.iter().filter(|s| !s.pixels.is_empty());
    let first = visible.next()?;
    let (mut x, mut y, mut right, mut bottom) =
        (first.x, first.y, first.x + first.len as i32, first.y + 1);
    for s in visible {
        x = x.min(s.x);
        y = y.min(s.y);
        right = right.max(s.x + s.len as i32);
        bottom = bottom.max(s.y + 1);
    }
    Some(Rect(x, y, right - x, bottom - y))
}

impl Desk<'_> {
    pub(super) fn building_portrait(&mut self, nation: &FlagSprites, slot: usize, area: Rect) {
        self.fitted_house(nation, slot, area, true);
    }

    pub(super) fn building_thumbnail(&mut self, nation: &FlagSprites, slot: usize, area: Rect) {
        // A map shadow can spill into the adjacent construction button.
        self.fitted_house(nation, slot, area, false);
    }

    fn fitted_house(&mut self, nation: &FlagSprites, slot: usize, area: Rect, shadow: bool) {
        let Some(main) = nation.shape(slot) else {
            return;
        };
        // Use the existing cached palette-preserving reductions. Always try
        // full size first. A long caption can leave less than a full house.
        for zoom in Zoom::ALL.into_iter().rev().filter(|z| u16::from(*z) <= 100) {
            let Some(Rect(x, y, w, h)) = bounds(main.at_zoom(zoom)) else {
                return;
            };
            if w > area.2 || h > area.3 {
                continue;
            }
            let left = area.0 + (area.2 - w) / 2 - x;
            let top = area.1 + (area.3 - h) / 2 - y;
            let shade = nation.shape(slot + 1).filter(|_| shadow);
            for shape in shade.into_iter().chain([main]) {
                let id = self.dst.shape_id(shape);
                blit_runs(
                    self.dst,
                    id,
                    left,
                    top,
                    &self.gfx.shadow,
                    shape.at_zoom(zoom).iter(),
                );
            }
            return;
        }
    }
}
