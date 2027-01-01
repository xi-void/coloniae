//! Gold post uses installed German strings and the ordinary world sprites.
use super::super::settings::Window;
use super::*;
use crate::logistics::mail::Notice;

impl Desk<'_> {
    pub(super) fn draw_post(
        &mut self,
        win: &Window,
        run: &Replay,
        flags: &FlagSprites,
        workers: Option<&crate::assets::Workers>,
    ) {
        use Notice::*;
        let art = &self.ui.art;
        let r = win.rect(11, 69, 230, 162);
        if self.skin().is_some() {
            self.letter_paper(r);
        } else {
            self.paper(r);
        }
        let mail = run.logistics().expect("game desktop").mailbox();
        let Some((m, pos, count)) = self.ui.desktop.post.current(mail) else {
            self.draw_caption(&art.labels[&469], r, false, None, Some(26), None);
            return;
        };
        if let Some(message) = run.campaign().and_then(|c| c.native_letter(m.notice)) {
            for (i, line) in diary_lines(message, b"", 26).iter().enumerate() {
                self.draw_caption(
                    line,
                    r.offset(4, 17 + 13 * i as i32, 222, 13),
                    false,
                    None,
                    Some(26),
                    None,
                );
            }
            self.post_time(r, m.tick, pos, count);
            return;
        }
        let id = match m.notice {
            Receipt(_) | Victory => return,
            Occupied => 462,
            Found(_) => 463,
            Enabled => 477,
            StoreReady => 480,
            NoOre => 481,
            DryWell => 482,
            NoShore => 483,
            ShipBuilt => 484,
            Captured => 486,
            Lost => 487,
            NoFish => 488,
            NoStone => 489,
            ExpeditionReady => 490,
            Landed => 491,
            Lookout => 492,
            LostLand => 494,
            Hit => 495,
            Attacked => 470,
            SaveDue { hour } => 473 + usize::from(hour),
        };
        let text = &art.labels[&id];
        if let Found(resource) = m.notice {
            let resource = &art.labels[&(464 + usize::from(resource))];
            let message = [
                resource.as_slice(),
                text.strip_prefix(b"%s").unwrap_or(text),
            ]
            .concat();
            self.draw_caption(&message, r, false, None, Some(26), None);
        } else if matches!(m.notice, SaveDue { .. }) {
            let extra = text.iter().filter(|&&b| b == b'@').count() as i32;
            if self.skin().is_some() {
                self.illustration(
                    crate::assets::visual::hud::Role::Dispatch,
                    r.offset(90, 91, 50, 45),
                );
                self.post_lines(r, text, 58 - extra * 7);
            } else {
                self.post_lines(r, text, (r.3 - 11) / 2 + 1 - extra * 11 / 2);
            }
        } else if self.skin().is_some() && m.notice == Lookout {
            self.illustration(
                crate::assets::visual::hud::Role::Tower,
                r.offset(72, 59, 86, 83),
            );
            self.post_lines(r, text, 25);
        } else if let Some(kind) = m.building {
            let slot = 250 + 5 * art.catalogue[usize::from(kind)].picture;
            let nation = match (workers, run.campaign()) {
                (Some(w), Some(c)) if usize::from(m.builder) <= c.opponents().count() => {
                    w.national(flags, c.cast(m.builder))
                }
                _ => flags,
            };
            let name =
                (m.notice == Enabled).then(|| &art.labels[&(65536 + 50 + usize::from(kind))]);
            if self.skin().is_some() {
                // A custom harbour name occupies the first 20 pixels. The
                // message starts below it and the timestamp starts at 144.
                let mut end = self.post_lines(r, text, 25);
                if let Some(name) = name {
                    end = self.post_lines(r, name, (end + 2).max(45));
                }
                let top = end + 3;
                self.building_portrait(nation, slot, r.offset(12, top, r.2 - 24, 144 - top - 3));
            } else {
                for i in [slot + 1, slot] {
                    if let Some(shape) = nation.shape(i) {
                        self.sprite(shape, (r.0 + 115, r.1 + 127));
                    }
                }
                self.post_lines(r, text, 25);
                if let Some(name) = name {
                    self.post_lines(r, name, 45);
                }
            }
        } else {
            if let Some(shape) = &self.gfx.boats[12] {
                self.sprite(shape, (r.0 + 116, r.1 + 97));
            }
            self.post_lines(r, text, 100);
        }
        // Position-only letters cannot identify a ship once it has moved.
        // Never attach the name of an unrelated vessel at that location.
        if let (Some(c), Some(at)) = (run.campaign(), m.at) {
            use crate::logistics::campaign::NameTarget;
            let key = match m.notice {
                StoreReady => Some(NameTarget::Harbor(at)),
                Landed | ExpeditionReady => {
                    let mut ships = c
                        .ships()
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| v.position() == at && v.expedition && !v.sailing());
                    ships
                        .next()
                        .map(|(i, _)| NameTarget::Ship(i))
                        .filter(|_| ships.next().is_none())
                }
                _ => None,
            };
            if let Some(name) = key.and_then(|key| c.maritime_name(key)) {
                self.maritime_text(name, r.offset(3, 3, 224, 17), 26);
            }
        }
        self.post_time(r, m.tick, pos, count);
    }

    fn post_time(&mut self, r: Rect, tick: u64, pos: usize, count: usize) {
        let art = &self.ui.art;
        let seconds = tick / 8;
        let header = String::from_utf8_lossy(&art.labels[&476])
            .replacen("%ld", &pos.to_string(), 1)
            .replacen("%ld", &count.to_string(), 1)
            .replacen("%ld", &(seconds / 3600).to_string(), 1)
            .replacen("%2.2ld", &format!("{:02}", seconds / 60 % 60), 1)
            .replacen("%2.2ld", &format!("{:02}", seconds % 60), 1);
        if self.skin().is_some() {
            self.lettering(
                header.as_bytes(),
                r.offset(22, 144, r.2 - 44, 13),
                12,
                skin::INK,
            );
            return;
        }
        self.draw_caption(
            header.as_bytes(),
            Rect(r.0, r.1 + 149, r.2, 9),
            true,
            None,
            Some(19),
            None,
        );
    }

    fn post_lines(&mut self, r: Rect, text: &[u8], y: i32) -> i32 {
        let mut end = y;
        for row in text.split(|&v| v == b'@') {
            if self.skin().is_some() {
                let top = end;
                end += 13;
                // Keep the text clear of the branch on the upper left.
                let (left, right) = if top < 64 { (71, 46) } else { (20, 20) };
                self.lettering(
                    row,
                    r.offset(left, top, r.2 - left - right, 13),
                    14,
                    skin::INK,
                );
                continue;
            }
            let width = settings::text_width(&self.ui.art.font, row);
            let right = r.0 + (r.2 - width) / 2 + width;
            let position = (right, r.1 + end, 26);
            end += 11;
            self.draw_caption(row, r, false, Some(position), None, None);
        }
        end
    }

    pub(super) fn mission_hint(&mut self, win: &Window, run: &Replay) {
        let Some((_, hint)) = run.campaign().and_then(|c| self.ui.art.briefing(c)) else {
            return;
        };
        let art = &self.ui.art;
        let (x, y) = (win.area.0, win.area.1);
        self.sprite(&art.sprites["cast_14"], (x + 434, y + 222));
        for (i, line) in diary_lines(hint, b"", 460 / 8 - 4)
            .iter()
            .take(250 / 14 - 1)
            .enumerate()
        {
            for (j, &ch) in line.iter().enumerate() {
                if let Some((advance, glyph)) = ch
                    .checked_sub(32)
                    .and_then(|id| art.font.get(id as usize))
                    .and_then(Option::as_ref)
                {
                    let left = x + 20 + 8 * j as i32 + (8 - advance) / 2;
                    self.clipped_sprite(glyph, win.area, (left, y + 30 + 14 * i as i32), 1);
                }
            }
        }
    }
}
