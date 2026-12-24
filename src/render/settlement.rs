use super::{
    blit, FlagSprites, Graphics, Node, Vertex, Workers, World, HEIGHT_SCALE, STEP_X, STEP_Y,
};
use crate::logistics::Worker;

pub(super) struct Painter<'a> {
    pub dst: &'a mut [u8],
    pub gfx: &'a Graphics,
    pub flags: &'a FlagSprites,
    pub phase: u8,
}
impl Painter<'_> {
    pub fn border(&mut self, corners: [Vertex; 4], bits: u8) {
        if bits & 0x70 == 0 {
            return;
        }
        let a = corners[0];
        let Some(marker) = self.flags.shape(0) else {
            return;
        };
        for (i, b) in corners[1..].iter().enumerate() {
            if bits & (16 << i) == 0 {
                continue;
            }
            for step in 0..=2 {
                blit(
                    self.dst,
                    marker,
                    a.x + (b.x - a.x) * step / 2,
                    a.y + (b.y - a.y) * step / 2,
                    &self.gfx.shadow,
                );
            }
        }
    }

    pub fn headquarters(&mut self, x: i32, y: i32, open: bool) {
        for slot in [251, 250, 254] {
            if slot != 254 || open {
                blit(
                    self.dst,
                    self.flags.shape(slot).unwrap(),
                    x,
                    y,
                    &self.gfx.shadow,
                );
            }
        }
        // Roman BLDINFO anchors the four manned HQ pennants.
        for i in 0..4 {
            let frame = (usize::from(self.phase) + 3 * i) % 8;
            blit(
                self.dst,
                self.gfx.shape(3162 + frame).unwrap(),
                x - 18,
                y - 114 + 3 * i as i32,
                &self.gfx.shadow,
            );
        }
    }
    pub fn board(&mut self, x: i32, y: i32, slot: usize) {
        let distance = 2 + 3 * (slot / 2) as i32;
        let dx = if slot.is_multiple_of(2) {
            distance
        } else {
            -distance
        };
        let dy = if slot >= 6 { 0 } else { 5 - (slot / 2) as i32 };
        blit(
            self.dst,
            self.gfx.shape(2223).unwrap(),
            x + dx,
            y + dy,
            &self.gfx.shadow,
        );
    }

    pub fn worker(
        &mut self,
        world: &World,
        home: Node,
        w: &Worker,
        art: &Workers,
        mut x: i32,
        mut y: i32,
    ) {
        let dir = w.facing as usize;
        let frame = if let Some(m) = w.motion {
            // Interpolate backwards from the projected destination. Shift
            // grade separately, preserving signed rounding on descending steps.
            let prev = w.node.adjacent(m.direction.opposite());
            let mut dx = (2 * (prev.x - w.node.x) + (prev.y & 1) - (w.node.y & 1)) * STEP_X / 2;
            let mut dy = (prev.y - w.node.y) * STEP_Y;
            if m.from == home {
                dx += 3;
                dy += 5;
            }
            if w.node == home {
                x += 3;
                y += 5;
                dx -= 3;
                dy -= 5;
            }
            let delta = i32::from(world.elevation(w.node)) - i32::from(world.elevation(m.from));
            let t = i32::from(m.remaining);
            x += (dx * t) >> 8;
            y += ((dy * t) >> 8) + ((delta * HEIGHT_SCALE * t) >> 8);
            usize::from(self.phase & 7)
        } else {
            6
        };
        let pose = art.pose(w.cargo.is_some(), w.fat(), dir, frame);
        for shape in [
            self.gfx.shape(900 + dir * 8 + frame).unwrap(),
            &pose.back,
            &pose.body,
        ] {
            blit(self.dst, shape, x, y, &self.gfx.shadow);
        }
    }
}
