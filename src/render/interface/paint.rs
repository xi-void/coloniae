//! Draw into the same indexed surface as the world, before the DAC conversion.
use super::settings::Part;
use super::*;
use crate::assets::theme::{Ornament as O, Panel as P, END_CAP, INSET};
mod icons;
mod labels;
mod mail;
mod portrait;
mod settings;
pub(super) mod skin;
pub(super) mod startup;
mod statistics;
mod trade;
mod windows;
use crate::assets::{Graphics, Shape};
use crate::logistics::Stage;
use crate::render::blit;
use crate::roads::Step;

pub(super) struct Desk<'a> {
    pub(super) dst: &'a mut Surface,
    pub(super) gfx: &'a Graphics,
    pub(super) ui: &'a Interface,
}

fn dim_behind_diary(dst: &mut Surface, gfx: &Graphics) {
    dst.shade_ink(0, dst.len());
    let dark = gfx.shadow.map(|v| gfx.shadow[usize::from(v)]);
    for pixel in dst.iter_mut() {
        *pixel = dark[usize::from(*pixel)];
    }
}

impl Interface {
    pub(in crate::render) fn draw(
        &self,
        dst: &mut Surface,
        gfx: &Graphics,
        camera: Camera,
        run: &Replay,
        (flags, workers): (&FlagSprites, Option<&crate::assets::Workers>),
        sample: impl FnOnce() -> Option<Point>,
    ) {
        debug_assert_eq!(dst.size, self.layout.world);
        Desk { dst, gfx, ui: self }.markers(camera, run.network());
        if let Some(hud) = &self.sakura {
            hud.draw(dst, self, run);
        }
        // DESKTOP::ShowMessage adds PANEL_DARK below the diary. With a
        // separate UI layer the uncovered world needs the same two remaps.
        if self.size != dst.size && run.campaign().is_some_and(|c| c.diary().is_some()) {
            dim_behind_diary(dst, gfx);
        }
        let mut cursor = None;
        self.layout.paint(dst, |dst| {
            cursor = self.draw_ui(dst, gfx, camera, run, (flags, workers), sample);
        });
        if let Some(hud) = &self.sakura {
            if let Some(skin) = &hud.windows {
                skin.finish(dst);
            }
            if let Some((role, point)) = cursor {
                if let Some((source, image)) = hud.cursor(role) {
                    sakura::draw(dst, source, image, point);
                } else {
                    // Palette cursors must also land above the native type.
                    self.layout.paint(dst, |dst| {
                        Desk { dst, gfx, ui: self }
                            .sprite(&self.art.theme.image(role).shape, point);
                    });
                }
            }
        }
    }
    fn draw_ui(
        &self,
        dst: &mut Surface,
        gfx: &Graphics,
        camera: Camera,
        run: &Replay,
        (flags, workers): (&FlagSprites, Option<&crate::assets::Workers>),
        sample: impl FnOnce() -> Option<Point>,
    ) -> Option<(O, Point)> {
        debug_assert_eq!(dst.size, self.size);
        let net = run.network();

        let mut desk = Desk { dst, gfx, ui: self };

        if self.sakura.is_none() {
            self.gold_hud(&mut desk, run, gfx);
        }
        let hover = self.mouse.and_then(|p| self.desktop.hit(p));

        for (z, pane) in self.desktop.stack.iter().enumerate() {
            let active = z + 1 == self.desktop.stack.len();
            match pane {
                Pane::Context(m) => desk.menu(m, run, flags, workers, active, hover == Some(z)),
                Pane::Settings(w) => {
                    desk.settings(w, run, active, flags, workers);
                    if w.view == View::Map && !w.folded {
                        let map = &self.desktop.minimap;
                        let area = map.area(w);
                        map.draw(desk.dst, area, run, gfx);
                        let center = camera.selected(run.world(), net);
                        let pos = minimap::Minimap::marker(run.world(), area, center);
                        if let Some(marker) = gfx.shape(23) {
                            // At original scale keep the Gold marker until the
                            // pointer enters the chart. The interactive outline
                            // uses the installed marker's own palette index.
                            if camera.zoom() == crate::render::Zoom::ORIGINAL
                                && !self.mouse.is_some_and(|p| area.contains(p))
                            {
                                desk.clipped_sprite(marker, area, pos, 128);
                            } else if let Some(&color) =
                                marker.spans.iter().find_map(|s| s.pixels.first())
                            {
                                minimap::Minimap::outline(desk.dst, area, run, camera, color);
                            }
                        }
                    }
                }
            }
        }
        if let Some(c) = run.campaign().filter(|c| c.diary().is_some()) {
            if let Some(skin) = desk.skin() {
                skin.dim();
            }
            dim_behind_diary(desk.dst, gfx);
            desk.diary(c)
        }
        if self.show_winner(run) {
            desk.winner(run.campaign().unwrap());
        }
        if let Some(dialog) = &self.files {
            desk.files(dialog);
        }
        // The extra sample is visual only. Keep the original position during
        // a captured gesture, including the anchored scroll and wait hands.
        let sampled = if self.left || self.right || self.files.as_ref().is_some_and(|d| d.waiting) {
            None
        } else {
            sample()
        };
        let (role, point) = self.cursor(net, sampled)?;
        if desk.skin().is_some()
            || (self.sakura.is_some() && matches!(role, O::Pointer | O::Pressed))
        {
            return Some((role, point));
        }
        desk.sprite(&self.art.theme.image(role).shape, point);
        None
    }

    // RGBA hands use screen coordinates. Installed hands retain their
    // individual offsets on the logical interface grid.
    pub(super) fn cursor(&self, net: &Network, sampled: Option<Point>) -> Option<(O, Point)> {
        let (x, y) = sampled.map(|p| self.layout.point(p)).or(self.mouse)?;
        let hand = |role, legacy| {
            let rgba = self
                .sakura
                .as_ref()
                .and_then(|hud| hud.cursor(role))
                .is_some();
            let point = if rgba {
                sampled
                    .or(self.world_mouse)
                    .unwrap_or_else(|| self.layout.screen((x, y)))
            } else {
                legacy
            };
            Some((role, point))
        };
        if self.files.as_ref().is_some_and(|d| d.waiting) {
            return hand(O::Wait, (x - 16, y - 16));
        }
        if self.sakura_windows() {
            if let Some(s) = self.scroll {
                return Some((O::Scroll, s.anchor));
            }
        } else if self.right {
            return Some((O::Scroll, (x - 15, y - 10)));
        }
        // The extra physical sample can cross a window boundary since
        // input processing. Choose the pin at the same point we paint.
        // Installed hands keep their original input-time hit test.
        let hit = if self.construction().is_some() {
            Some((x, y))
        } else {
            self.mouse
        };
        if self.files.is_none()
            && self.visible_draft(net).is_some()
            && self.activity().is_none()
            && !hit.is_some_and(|p| self.desktop.covers(p))
        {
            return if self.left {
                hand(O::RoadPressed, (x - 10, y - 6))
            } else {
                hand(O::Road, (x - 10, y - 7))
            };
        }
        hand(if self.left { O::Pressed } else { O::Pointer }, (x, y))
    }

    fn gold_hud(&self, desk: &mut Desk, run: &Replay, gfx: &Graphics) {
        // The layout creates a fresh resized frame when the scale changes.
        // Its installed source is stable even when its spans move.
        if desk.dst.trace.is_some() {
            let src = &self.art.theme.image(frame_source(self.size)).shape;
            let id = desk.dst.shape_id(src);
            super::super::blit_runs(desk.dst, id, 0, 0, &gfx.shadow, self.mask.spans.iter());
        } else {
            desk.sprite(&self.mask, (0, 0));
        }
        for role in [O::UpperLeft, O::UpperRight, O::LowerLeft, O::LowerRight] {
            desk.ornament(role);
        }
        let mail = run.logistics().map(|l| l.mailbox());
        let unread = mail.is_some_and(|m| m.fresh()) && !self.view_open(View::Post);
        let over = self.panel_at_mouse().filter(|_| {
            !self.right
                && self.files.is_none()
                && !self.show_winner(run)
                && !run.campaign().is_some_and(|c| c.diary().is_some())
        });
        for (i, id) in [32, 174, 65, if unread { 41 } else { 44 }]
            .into_iter()
            .enumerate()
        {
            let i = i as i32;
            let r = panel(self.size, i);
            let inside = over == Some(i);
            let captured = self.panel_press == Some(i);
            let hover = if self.left {
                captured && !inside
            } else {
                inside && !captured
            };
            // Gold LOOK_BACKONLY tiles the full cell. Only a physical press
            // brightens both the background and icon, before Post adds text.
            desk.tile(if hover { P::GreenHover } else { P::Green }, r);
            desk.clipped_sprite(&self.art.icons[&id], r, r.center(), 128);
            if self.left && captured && inside {
                for _ in 0..2 {
                    desk.tint(r, &gfx.highlight);
                }
            }
            if i == 3 {
                if let Some(mail) = mail.filter(|m| !m.letters.is_empty()) {
                    desk.draw_caption(
                        mail.letters.len().to_string().as_bytes(),
                        Rect(r.0, r.1 + 23, r.2, 9),
                        true,
                        None,
                        Some(1),
                        None,
                    );
                }
            }
        }
        // DESK::Draw lays the stone lip over the bottom two rows of the cells.
        desk.ornament(O::Toolbar);
        if self.accelerated {
            desk.sprite(&self.art.icons[&146], (self.size.w - 56, 32));
        }
        if let Some(rate) = self.rate {
            desk.tile(P::Button, Rect(self.size.w - 108, 21, 33, 21));
            desk.label(
                format!("{rate}x").as_bytes(),
                Rect(self.size.w - 113, 20, 43, 23),
                false,
            );
        }
    }
}

impl Desk<'_> {
    fn files(&mut self, d: &FileDialog) {
        use super::files::Part as Control;
        let art = &self.ui.art;
        let state = |part| d.state(part, self.ui.mouse);
        self.frame(d.area, P::Pattern);
        let title = d.rect(Control::Title);
        if self.skin().is_none() && state(Control::Title).0 {
            self.tile(P::SelectedTitle, title);
        }
        let title_id = if d.mode == FileMode::Save { 194 } else { 195 };
        if self.skin().is_some() {
            self.title(
                &art.labels[&title_id],
                title,
                if state(Control::Title).0 {
                    P::SelectedTitle
                } else {
                    P::ActiveTitle
                },
            );
        } else {
            self.label(&art.labels[&title_id], title, false);
        }
        for (part, names) in [
            (Control::Close, [P::Close, P::CloseHover, P::ClosePressed]),
            (Control::Roll, [P::Roll, P::RollHover, P::RollPressed]),
        ] {
            let (down, over) = state(part);
            self.tile(
                names[if down { 2 } else { usize::from(over) }],
                d.rect(part),
            );
        }
        if d.folded() {
            return;
        }
        let mut button = |part, text: &[u8], selected: bool| {
            let r = d.rect(part);
            let (down, hover) = state(part);
            self.choice_button(r, 0, down, hover, selected);
            self.button_label(text, r, down);
        };
        for i in 0..d.rows() {
            if !d.enabled(i) {
                continue;
            }
            let text: &[u8] = match &d.entries[i] {
                FileEntry::Saved(s) => s,
                FileEntry::Empty => &art.labels[&316],
                FileEntry::Damaged => art.tr("save.damaged"),
            };
            button(Control::Row(i), text, false);
        }
        button(Control::Cancel, &art.labels[&217], false);
        if d.mode == FileMode::Save {
            for (i, rate) in Interval::ALL.into_iter().enumerate() {
                button(
                    Control::Interval(rate),
                    &art.labels[&(556 + i)],
                    rate == d.interval,
                );
            }
            self.label(&art.labels[&555], d.area.offset(25, 280, 200, 20), false);
        } else {
            for i in 0..d.rows() {
                if !d.enabled(i) {
                    let r = d.rect(Control::Row(i));
                    if self.skin().is_some() {
                        self.face(r, false, false);
                    }
                    self.button_label(&art.labels[&316], r, false);
                    if self.skin().is_some() {
                        self.tint(r, &self.gfx.panel_shade);
                    }
                }
            }
        }
        if !d.message.is_empty() {
            let cancel = d.rect(Control::Cancel);
            self.label(art.tr(&d.message), cancel.offset(-7, -22, 224, 20), false);
        }
    }

    fn ornament(&mut self, role: O) {
        let image = self.ui.art.theme.image(role);
        let origin = anchor(self.ui.size, role, image.width, image.shape.height as i32);
        self.sprite(
            &image.shape,
            (origin.0 + image.hotspot.0, origin.1 + image.hotspot.1),
        );
    }
    pub(super) fn sprite(&mut self, shape: &Shape, (x, y): Point) {
        blit(self.dst, shape, x, y, &self.gfx.shadow);
    }
    fn slot(&mut self, id: usize, p: Point) {
        if self.skin().is_some() && matches!(id, 2298 | 2299) {
            let r = if id == 2298 {
                Rect(p.0 - 12, p.1 - 12, 25, 25)
            } else {
                Rect(p.0 - 12, p.1 - 4, 25, 12)
            };
            self.fill(r, 0xff142640);
            self.outline(r, 0xff685035);
            return;
        }
        if let Some(s) = self.gfx.shape(id) {
            self.sprite(s, p);
        }
    }
    fn markers(&mut self, camera: Camera, net: &Network) {
        let world = net.base.world;
        let ui = self.ui;
        let screen = |n| camera.local(world, net, n);
        self.dst.grid = camera.viewport().1;
        let (w, h) = self.dst.grid.extent(self.dst.size);
        let copies = |at: i32, period: i32, edge: i32| {
            let first = (at + 56).rem_euclid(period) - 56;
            (first..edge + 56).step_by(period as usize)
        };
        let mut mark = |id, (x, y): Point| {
            let art = ui
                .construction()
                .and_then(|set| set.marker(id, camera.zoom()));
            if art.is_none() && camera.zoom() == super::super::Zoom::ORIGINAL {
                self.slot(id, (x, y));
                return;
            }
            for px in copies(x, world.width() * super::super::STEP_X, w) {
                for py in copies(y, world.height() * super::super::STEP_Y, h) {
                    if let Some(marker) = art {
                        let point = self.dst.grid.pixel((px, py));
                        super::super::blit_marker(self.dst, marker, point, 255);
                    } else {
                        self.slot(id, (px, py));
                    }
                }
            }
        };
        let draft = ui.visible_draft(net);
        if let Some(draft) = draft {
            let here = draft.tip();
            let (x, y) = screen(here);
            let height = |n| i32::from(net.queries().elevation(n));
            for d in Direction::ALL {
                let Ok(step) = net.preview_step(0, d) else {
                    continue;
                };
                let n = world.neighbour(here, d);
                let (u, v) = screen(n);
                let rise = height(n) - height(here);
                let grade = if rise < 0 {
                    63 + (-rise).min(3)
                } else {
                    60 + rise.min(3)
                } as usize;
                match step {
                    Step::Back => mark(67, (u, v)),
                    Step::Extend => mark(grade, (u, v)),
                    Step::Join(_) | Step::Split(_) => {
                        mark(grade, Camera::road_midpoint(world, (x, y), (u, v)));
                        mark(20, (u, v));
                    }
                }
            }
            mark(21, (x, y));
        } else if let Some(menu) = ui.activity().and_then(|i| ui.desktop.stack[i].context()) {
            mark(20, screen(menu.node));
        }
        if let Some(node) = ui.hovered_node(camera, net) {
            let cursor = if draft.is_none() {
                Aid::at(net, node).map(Aid::cursor)
            } else {
                None
            };
            mark(cursor.unwrap_or(22), screen(node));
        }
        self.dst.grid = Default::default();
    }

    // A selected Sakura face already includes the pressed fill. Gold
    // instead remaps the bevel interior before painting its contents.
    fn choice_button(&mut self, r: Rect, look: usize, down: bool, hover: bool, selected: bool) {
        self.bevel(r, look, down || (selected && self.skin().is_some()), hover);
        if selected && self.skin().is_none() {
            self.selected_button(r, hover);
        }
    }

    // Only layout rectangles wholly inside the fixed desktop reach these helpers.
    // CONTROL::SetState is independent of the momentary pressed bevel.
    // DrawButton remaps the background before the icon or text is drawn.
    fn selected_button(&mut self, r: Rect, hover: bool) {
        if self.skin().is_some() {
            // Use the owning pane's hit test. The mouse can be inside an
            // obscured control or a modal dialog can own keyboard focus.
            self.face(r, true, hover);
            return;
        }
        let inside = r.offset(2, 2, r.2 - 4, r.3 - 4);
        for _ in 0..4 {
            self.tint(inside, &self.gfx.highlight);
        }
    }

    fn tile(&mut self, name: P, r: Rect) {
        if self.skin().is_some() {
            self.corner(r, name);
            return;
        }
        self.tile_from(name, r, (0, 0));
    }
    // BACKDROP::Draw aligns the pattern with the outer window, even
    // when the client rectangle is clipped by the frame.
    fn backdrop(&mut self, name: P, r: Rect) {
        self.tile_from(name, r, (11, 21));
    }
    fn tile_from(&mut self, name: P, Rect(x, y, w, h): Rect, (ox, oy): (usize, usize)) {
        let tile = self.ui.art.theme.tile(name);
        let rows = tile.pixels.len() / tile.w;
        // A chart-sized backdrop repeats the same source rows many
        // times. Copy contiguous runs with the original outer-frame phase.
        let stride = self.dst.stride();
        let col = ox % tile.w;
        let width = w as usize;
        let first = width.min(tile.w - col);
        for dy in 0..h as usize {
            let start = (y as usize + dy) * stride + x as usize;
            self.dst.cover(start, width);
            if dy >= rows {
                let previous = start - rows * stride;
                self.dst.copy_within(previous..previous + width, start);
            } else {
                let source = ((dy + oy) % rows) * tile.w;
                let pattern = &tile.pixels[source..source + tile.w];
                let line = &mut self.dst[start..start + width];
                line[..first].copy_from_slice(&pattern[col..col + first]);
                for span in line[first..].chunks_mut(tile.w) {
                    span.copy_from_slice(&pattern[..span.len()]);
                }
            }
            if let Some(t) = &self.dst.trace {
                self.dst.tag(t.tile(name), start, width, false);
            }
        }
    }
    fn black(&mut self, Rect(x, y, w, h): Rect) {
        for dy in y..y + h {
            let start = dy as usize * self.dst.stride() + x as usize;
            self.dst.cover_solid(start, w as usize);
            self.dst[start..start + w as usize].fill(252);
        }
    }
    fn winner(&mut self, c: &crate::logistics::campaign::Campaign) {
        let ids: Vec<_> = (0..=c.opponents().count() as u8)
            .filter(|&p| c.won(p))
            .collect();
        let art = &self.ui.art;
        let (x, y) = (self.ui.size.w / 2 - 120, self.ui.size.h / 2 - 120);
        self.frame(Rect(x, y, 240, 240), P::Green);
        let title = Rect(x + 36, y + 1, 169, 20);
        if self.skin().is_some() {
            self.title(&art.labels[&561], title, P::ActiveTitle);
            let close = Rect(x + 1, y + 1, 16, 16);
            let over = self.ui.mouse.is_some_and(|p| close.contains(p));
            self.corner(
                close,
                if self.mouse_down_on(close) {
                    P::ClosePressed
                } else if over {
                    P::CloseHover
                } else {
                    P::Close
                },
            );
        } else {
            self.label(&art.labels[&561], title, false);
        }
        self.label(
            &art.labels[&if ids.len() > 1 { 565 } else { 564 }],
            Rect(x, y + 40, 240, 20),
            false,
        );
        let mut left = x + 120 - 18 * ids.len() as i32;
        for id in ids {
            self.sprite(&art.portraits[usize::from(c.cast(id))], (left + 18, y + 94));
            for row in y + 118..y + 126 {
                let start = row as usize * self.dst.stride() + left as usize;
                self.dst.cover(start, 36);
                self.dst[start..start + 36].fill(129 + 4 * c.color_slot(id));
            }
            left += 36;
        }
        for (r, end) in Interface::winner_controls(self.ui.size) {
            let down = self.ui.diary_down == Some(end) && self.mouse_down_on(r);
            self.button(r, usize::from(end), down, true);
            self.button_label(&art.labels[&if end { 563 } else { 562 }], r, down);
        }
    }
    fn diary(&mut self, c: &crate::logistics::campaign::Campaign) {
        let Some((story, hint)) = self.ui.art.briefing(c) else {
            return;
        };
        let art = &self.ui.art;
        let (x, y) = (self.ui.size.w / 2 - 300, self.ui.size.h / 2 - 220);
        self.frame(Rect(x, y, 600, 440), P::Green);
        let title = Rect(x + 36, y + 1, 529, 20);
        if self.skin().is_some() {
            self.title(&art.labels[&180], title, P::ActiveTitle);
        } else {
            self.label(&art.labels[&180], title, false);
        }
        let cast = &art.sprites["cast_01"];
        let width = art.cast_width;
        let height = cast.height as i32;
        // SHAPEPANEL draws the bitmap at the center of the reserved area.
        self.sprite(
            cast,
            (x + 570 - width + width / 2, y + 410 - height + height / 2),
        );
        let columns = ((560 - width) / 8 - 4) as usize;
        let lines = diary_lines(story, hint, columns);
        for (i, line) in lines.iter().enumerate().take(390 / 14 - 1) {
            for (j, &ch) in line.iter().enumerate() {
                if let Some((advance, glyph)) = ch
                    .checked_sub(32)
                    .and_then(|id| art.font.get(id as usize))
                    .and_then(Option::as_ref)
                {
                    let left = x + 20 + 8 * j as i32 + (8 - advance) / 2;
                    // TEXTOUT::Put centers the glyph in an eight-pixel cell.
                    // Proportional Width omits codes above BF, including ß.
                    self.clipped_sprite(
                        glyph,
                        Rect(x, y, 600, 440),
                        (left, y + 30 + 14 * i as i32),
                        1,
                    );
                }
            }
        }
        let won = c.result() == crate::logistics::campaign::ResultState::Victory;
        for (r, gate) in Interface::diary_controls(self.ui.size, won) {
            if gate && !won {
                continue;
            }
            let down = self.ui.diary_down == Some(gate) && self.mouse_down_on(r);
            self.button(r, usize::from(gate), down, true);
            self.button_label(&art.labels[&if gate { 145 } else { 144 }], r, down);
        }
    }
    fn frame(&mut self, area: Rect, pattern: P) {
        if self.skin().is_some() {
            self.shell(area);
            return;
        }
        let Rect(x, y, w, h) = area;
        self.black(area);
        self.tile(P::LeftCap, Rect(x + 1, y + 1, 35, 20));
        self.tile(P::RightCap, Rect(x + w - 35, y + 1, 34, 20));
        self.tile(P::ActiveTitle, Rect(x + 36, y + 1, w - 71, 20));
        self.tile(P::LeftFrame, Rect(x + 1, y + 21, 10, h - 22));
        self.tile(P::RightFrame, Rect(x + w - 11, y + 21, 10, h - 22));
        self.tile(P::BottomFrame, Rect(x + 1, y + h - 12, w - 2, 11));
        self.backdrop(pattern, Rect(x + 11, y + 21, w - 22, h - 32));
        for (dx, dy) in [(1, h - 17), (w - 17, 1), (w - 17, h - 17)] {
            self.tile(P::Corner, Rect(x + dx, y + dy, 16, 16));
        }
        self.tile(P::Close, Rect(x + 1, y + 1, 16, 16));
    }
    fn mouse_down_on(&self, rect: Rect) -> bool {
        self.ui.left && self.ui.mouse.is_some_and(|p| rect.contains(p))
    }

    fn button(&mut self, rect: Rect, look: usize, pressed: bool, active: bool) {
        let hover = active && self.ui.mouse.is_some_and(|p| rect.contains(p));
        let Rect(x, y, w, h) = rect;
        if self.skin().is_some() {
            self.face(rect, pressed, hover);
            return;
        }
        let edge = [P::ButtonEdge, P::RedEdge, P::GreenEdge][look];
        self.black(rect);
        if pressed {
            self.tile(edge, Rect(x + w - 2, y + 2, 2, h - 2));
            self.tile(edge, Rect(x + 2, y + h - 2, w - 4, 2));
        } else {
            self.tile(edge, Rect(x, y, w - 2, 2));
            self.tile(edge, Rect(x, y + 2, 2, h - 4));
        }
        self.tile(
            [
                [P::Button, P::ButtonHover],
                [P::Red, P::RedHover],
                [P::Green, P::GreenHover],
            ][look][usize::from(hover)],
            Rect(x + 2, y + 2, w - 4, h - 4),
        );
    }
}

// TEXTLIST treats each pair of @ bytes like CRLF and wraps on byte cells.
fn diary_lines<'a>(story: &'a [u8], hint: &'a [u8], columns: usize) -> Vec<&'a [u8]> {
    let mut lines = Vec::new();
    for mut text in [story, hint].into_iter().filter(|s| !s.is_empty()) {
        if !lines.is_empty() {
            // MISSIONWIN adds a separate string with two CRLFs.
            // TEXTLIST appends both empty lines and the empty tail.
            lines.extend([&[][..]; 3]);
        }
        loop {
            let end = text
                .windows(2)
                .position(|p| p == b"@@" || p == b"\r\n")
                .unwrap_or(text.len());
            let mut line = &text[..end];
            while line.len() > columns {
                let split = line[..=columns]
                    .iter()
                    .rposition(|&b| b == b' ')
                    .filter(|&n| n > 0)
                    .unwrap_or(columns);
                lines.push(&line[..split]);
                line = &line[split..];
                while line.first() == Some(&b' ') {
                    line = &line[1..]
                }
            }
            lines.push(line);
            if end == text.len() {
                break;
            }
            text = &text[end + 2..];
        }
    }
    lines
}

#[test]
fn diary_cell_wrap_preserves_each_gold_line_break() {
    let lines = diary_lines(b"aa bbb c@@@@@@d", b"end", 5);
    assert_eq!(
        lines,
        ["aa", "bbb c", "", "", "d", "", "", "", "end"].map(str::as_bytes)
    );
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_road_markers_follow_signed_grade_and_skip_illegal_directions() {
    use crate::roads::Change;
    use crate::world::{Ground, World, WorldRules};
    use Direction::*;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let world = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    for set in 0..=2 {
        let mut net = Network::new(&world, &rules);
        let start = Node { x: 16, y: 16 };
        let Change::Placed(id) = net.apply(0, Edit::Place(start)).unwrap() else {
            panic!()
        };
        let tip = world.neighbour(start, East);
        let end = world.neighbour(tip, East);
        net.apply(0, Edit::Place(end)).unwrap();
        net.apply(0, Edit::Begin(id, Kind::Land)).unwrap();
        net.survey(start, 10);
        for (d, h) in Direction::ALL.into_iter().zip([10, 11, 12, 17, 9, 7]) {
            net.survey(world.neighbour(start, d), h);
        }
        let camera = Camera::at_site(&world, &net, start);
        let gfx = Graphics::load(&root, set).unwrap();
        let ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
        let check = |net: &Network, slots: &[(usize, Point)]| {
            let mut actual = Surface::new(Resolution::default(), 1);
            Desk {
                dst: &mut actual,
                gfx: &gfx,
                ui: &ui,
            }
            .markers(camera, net);
            let mut expected = Surface::new(Resolution::default(), 1);
            for &(id, (x, y)) in slots {
                let shape = gfx.shape(id).unwrap();
                assert!(!shape.spans.is_empty());
                blit(&mut expected, shape, x, y, &gfx.shadow);
            }
            assert!(actual == expected, "marker placement on set {set}");
        };
        let screen = |net: &Network, n| camera.screen(&world, net, n);
        let mut slots: Vec<_> = Direction::ALL
            .into_iter()
            .zip([60, 61, 62, 63, 64, 66])
            .map(|(d, id)| (id, screen(&net, world.neighbour(start, d))))
            .collect();
        slots.push((21, screen(&net, start)));
        check(&net, &slots);
        net.apply(0, Edit::Step(East)).unwrap();
        net.survey(end, 8);
        for d in [SouthEast, SouthWest, NorthWest, NorthEast] {
            net.set_object(world.neighbour(tip, d), 0xc400);
        }
        let (x, y) = screen(&net, tip);
        let (u, v) = screen(&net, end);
        check(
            &net,
            &[
                (65, ((x + u) / 2, (y + v) / 2)),
                (20, (u, v)),
                (67, screen(&net, start)),
                (21, (x, y)),
            ],
        );
        // Original palette colors differ by terrain set. Check the
        // distinguishing hue in each grade without storing artwork.
        for slot in 60..=66 {
            let pixels = gfx
                .shape(slot)
                .unwrap()
                .spans
                .iter()
                .flat_map(|r| &r.pixels);
            assert!(pixels
                .map(|&idx| gfx.palette[usize::from(idx)])
                .any(|color| {
                    let [_, r, g, b] = color.to_be_bytes();
                    match slot {
                        60 | 61 | 64 => g > r && g > b,
                        62 | 65 => r == g && g > b,
                        _ => r > g && r > b,
                    }
                }));
        }
    }
}

// DESKRES uses one full-size mask, then separate statues and panel.
// Keep each native mask verbatim. Extend the straight runs once at startup
// for wide desktops, leaving both ends and their transparency untouched.
pub(super) fn anchor(size: Resolution, role: O, width: i32, height: i32) -> Point {
    let right = size.w - INSET - width;
    let bottom = size.h - INSET - height;
    match role {
        O::UpperLeft => (INSET, INSET),
        O::UpperRight => (right, INSET),
        O::LowerLeft => (INSET, bottom),
        O::LowerRight => (right, bottom),
        O::Toolbar => ((size.w - width) / 2, size.h - height),
        _ => unreachable!(),
    }
}

fn frame_source(size: Resolution) -> O {
    match (size.w, size.h) {
        (800, 600) => O::Frame800,
        (1024, 768) => O::Frame1024,
        _ => O::Frame640,
    }
}
pub(super) fn desktop_mask(art: &InterfaceArt, size: Resolution) -> Shape {
    use crate::assets::Span;
    let image = art.theme.image(frame_source(size));
    let original = &image.shape;
    // Preserve 128px at both ends, repeating the interior of the VGA frame.
    fn runs(source: i32, dest: i32) -> Vec<(i32, i32, i32)> {
        if source == dest {
            return vec![(0, source, 0)];
        }
        let mut v = vec![(0, END_CAP, 0)];
        let mut start = END_CAP;
        while start < dest - END_CAP {
            let count = (source - 2 * END_CAP).min(dest - END_CAP - start);
            v.push((END_CAP, END_CAP + count, start - END_CAP));
            start += count;
        }
        v.push((source - END_CAP, source, dest - source));
        v
    }
    let xs = runs(image.width, size.w);
    let mut spans = Vec::new();
    for (top, bottom, dy) in runs(original.height as i32, size.h) {
        for s in &original.spans {
            let (sx, sy) = (s.x + image.hotspot.0, s.y + image.hotspot.1);
            if !(top..bottom).contains(&sy) {
                continue;
            }
            for &(left, right, dx) in &xs {
                let x = left.max(sx);
                let end = right.min(sx + s.len as i32);
                if x >= end {
                    continue;
                }
                let len = (end - x) as usize;
                let offset = (x - sx) as usize;
                spans.push(Span {
                    x: x + dx,
                    y: sy + dy,
                    len,
                    pixels: if s.pixels.is_empty() {
                        vec![]
                    } else {
                        s.pixels[offset..offset + len].to_vec()
                    },
                });
            }
        }
    }
    Shape {
        scales: Default::default(),
        height: size.h as usize,
        hot_y: 0,
        spans,
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn settings_fit_each_logical_desktop_including_tool_and_military_controls() {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&dir, 0).unwrap();
    let art = InterfaceArt::load(&dir, &gfx).unwrap();
    for size in Resolution::ALL {
        let mut settings = Desktop::new(size);
        for view in [
            View::Main,
            View::Tools,
            View::Goods,
            View::Transport,
            View::Military,
            View::Fleet,
            View::Options,
            View::Midi,
            View::Document(1),
            View::Quit,
        ]
        .into_iter()
        .chain((0..art.help.len()).map(View::Help))
        {
            settings.toggle(view, &art);
            let win = settings.front().unwrap();
            let check = |Rect(x, y, w, h): Rect| {
                assert!(
                    size.contains((x, y)) && size.contains((x + w - 1, y + h - 1)),
                    "{size:?} {x} {y} {w} {h}"
                );
            };
            check(win.area);
            win.buttons(&art, |_, rect, _, _| check(rect));
            assert!(settings.dismiss());
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn only_the_activity_window_marks_a_selected_node() {
    use crate::{
        assets::Map,
        logistics::{schedule_timber, GoldStart, Stock},
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let mut ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
    let start = map.start.unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        start,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_timber(&mut run).unwrap();
    for _ in 0..21 {
        run.step();
    }
    let site = run
        .logistics()
        .unwrap()
        .buildings()
        .next()
        .unwrap()
        .position;
    let camera = Camera::at_site(run.world(), run.network(), start);
    let draw = |ui: &Interface| {
        let mut actual = Surface::new(ui.size, 1);
        Desk {
            dst: &mut actual,
            gfx: &gfx,
            ui,
        }
        .markers(camera, run.network());
        actual
    };
    let mut expected = Surface::new(ui.size, 1);
    for node in [start, site] {
        ui.inspect(&run, node, ui.size.center());
        assert!(draw(&ui) == expected);
    }
    assert_eq!(ui.desktop.stack.len(), 2);
    let gate = run.world().neighbour(start, Direction::SouthEast);
    ui.inspect(&run, gate, ui.size.center());
    let (x, y) = camera.screen(run.world(), run.network(), gate);
    blit(&mut expected, gfx.shape(20).unwrap(), x, y, &gfx.shadow);
    assert!(draw(&ui) == expected);
    assert!(ui.dismiss());
    assert!(draw(&ui) == Surface::new(ui.size, 1));
}
