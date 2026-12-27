//! Only terrain survives a zoom round trip. Roads, borders,
//! animation, palette and objects always use the current frame's inputs.
use super::{Camera, Surface};
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct TerrainCache(VecDeque<(Camera, Surface)>);

impl TerrainCache {
    // Room for the three inactive views of a 100/75/50/25 sweep.
    const LIMIT: usize = 3;

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn switch(&mut self, old: Camera, new: Camera, active: &mut Surface) -> bool {
        // Keep at most one position per zoom. Recycle the oldest surface on
        // a miss and leave the caller to repaint it at the new projection.
        let slot = self.0.iter().position(|(c, _)| c.zoom() == new.zoom());
        let entry = if let Some(i) = slot {
            self.0.remove(i)
        } else if self.0.len() == Self::LIMIT {
            self.0.pop_front()
        } else {
            None
        };
        let hit = entry.as_ref().is_some_and(|(c, _)| *c == new);
        let mut pixels = entry.map_or_else(
            || {
                let mut s = Surface::world(
                    active.size,
                    (!active.ink.is_empty()).then_some(active.shadow),
                );
                if !active.surf.is_empty() {
                    s.surf.resize(s.len(), Default::default());
                }
                s.trace = active.trace.as_ref().map(|t| t.blank(s.len()));
                s
            },
            |(_, s)| s,
        );
        std::mem::swap(active, &mut pixels);
        self.0.push_back((old, pixels));
        hit
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.0
            .iter()
            .map(|(_, s)| s.len() + s.ink.len() * size_of::<u32>() + size_of_val(s.surf.as_slice()))
            .sum()
    }
}
