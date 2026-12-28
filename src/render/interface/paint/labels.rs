//! Gold MAPPOS::DrawObjects and DrawLabel. The two baselines stay put
//! even when the other line is hidden. Keep the installed DOS glyph bytes.
use super::super::context::HOUSE;
use super::*;
use crate::logistics::Building;
use std::io::Write;

const YELLOW: u8 = 132;
const RED: u8 = 137;

impl Interface {
    pub(in crate::render) fn building_labels(
        &self,
        dst: &mut Surface,
        gfx: &Graphics,
        run: &Replay,
        node: Node,
        (x, y): Point,
    ) {
        // The enclosing object pass has already rejected unexplored nodes.
        if !(self.house_names || self.house_status)
            || run.network().queries().owner(node) != Some(0)
        {
            return;
        }
        let Some(l) = run.logistics() else { return };
        let building = l.building_at(node);
        let kind = if let Some(b) = building {
            b.kind as usize
        } else if l.has_headquarters() && node == l.depot().position {
            super::super::context::HQ
        } else {
            return;
        };
        let mut desk = Desk { dst, gfx, ui: self };
        if self.house_names {
            let name = &self.art.labels[&(HOUSE + kind)];
            if !desk.world_label(name, (x, y), true, skin::IVORY) {
                desk.map_text(name, x, y - 24, YELLOW);
            }
        }
        if let Some(b) = building.filter(|_| self.house_status) {
            desk.building_status(run, b, x, y);
        }
    }
}

impl Desk<'_> {
    fn status_line(&mut self, text: &[u8], x: i32, y: i32, color: u8) {
        let rgba = match color {
            RED => 0xffff9489,
            5 => 0xffffbe60,
            45 => 0xff8ff1bc,
            _ => 0xffffd681,
        };
        if !self.world_label(text, (x, y), false, rgba) {
            self.map_text(text, x, y - 16, color);
        }
    }

    fn building_status(&mut self, run: &Replay, b: &Building, x: i32, y: i32) {
        let l = run.logistics().unwrap();
        let labels = &self.ui.art.labels;
        if b.stage != Stage::Ready {
            self.status_line(&labels[&549], x, y, YELLOW);
        } else if b.kind.store() {
            // An occupied store has no second line.
        } else if !b.staffed() {
            self.status_line(&labels[&544], x, y, RED);
        } else if b.kind.garrison() != 0 {
            let at = b.position;
            let extra = run
                .campaign()
                .map_or_else(|| l.local_ranks(at), |c| c.ranks(at));
            let count = l.stationed(b, extra).iter().sum::<usize>();
            if let Some(text) = self.ui.art.garrisons.get(count) {
                self.status_line(text, x, y, YELLOW);
            }
        } else if !l.management().producing(b.flag) {
            self.status_line(&labels[&546], x, y, RED);
        } else if b.kind.shows_productivity() {
            let value = b.productivity;
            let mut line = [0; 6];
            let mut tail = &mut line[..];
            write!(tail, "({value}%)").expect("u8 fits three digits");
            let remaining = tail.len();
            let used = line.len() - remaining;
            self.status_line(&line[..used], x, y, settings::productivity_color(value));
        }
    }

    fn map_text(&mut self, text: &[u8], x: i32, y: i32, color: u8) {
        let r = Rect(12, 12, self.dst.size.w - 24, self.dst.size.h - 24);
        let glyphs = text.iter().filter_map(|&c| {
            self.ui
                .art
                .numbers
                .get(usize::from(c.checked_sub(32)?))?
                .as_ref()
        });
        let width = settings::text_width(&self.ui.art.numbers, text);
        let mut left = x - width / 2;
        for (advance, glyph) in glyphs {
            self.clipped_sprite(glyph, r, (left, y), color);
            left += advance;
        }
    }
}
