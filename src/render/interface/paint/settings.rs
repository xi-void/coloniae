//! Gold priority windows use the original indexed surface, including fonts.
//! The control rectangles are also used by the mouse dispatcher.
use super::super::options::{Control, ROWS};
use super::*;

impl Desk<'_> {
    // The map hotspot sits near the waterline. Align the visible sail and
    // hull to the portrait area without changing the map's sprite origin.
    pub(super) fn ship_portrait(&mut self, area: Rect) {
        let Some(ship) = &self.gfx.boats[12] else {
            return;
        };
        let Some(first) = ship.spans.first() else {
            return;
        };
        let (mut left, mut right) = (first.x, first.x);
        let (mut top, mut bottom) = (first.y, first.y);
        for span in &ship.spans {
            left = left.min(span.x);
            right = right.max(span.x + span.len as i32);
            top = top.min(span.y);
            bottom = bottom.max(span.y + 1);
        }
        let dx = area.0 + (area.2 - (right - left)) / 2 - left;
        let dy = area.1 + (area.3 - (bottom - top)) / 2 - top;
        self.sprite(ship, (dx, dy));
    }

    pub(super) fn settings(
        &mut self,
        win: &super::super::settings::Window,
        run: &Replay,
        active: bool,
        flags: &FlagSprites,
        workers: Option<&crate::assets::Workers>,
    ) {
        let s = &self.ui.desktop;
        if let Some(key) = win
            .panel_state(s, active)
            .filter(|_| self.dst.trace.is_none() && self.skin().is_none())
        {
            let Rect(x, y, w, h) = win.area;
            let width = w as usize;
            let stride = self.dst.stride();
            let start = y as usize * stride + x as usize;
            let mut panel = win.panel.borrow_mut();
            if let Some((_, pixels)) = panel.as_ref().filter(|(state, _)| *state == key) {
                for (i, line) in pixels.chunks_exact(width).enumerate() {
                    let offset = start + i * stride;
                    self.dst.cover(offset, width);
                    self.dst[offset..offset + width].copy_from_slice(line);
                }
            } else {
                if !self.settings_base(win, run, active) {
                    return;
                }
                let mut pixels = panel.take().map(|(_, pixels)| pixels).unwrap_or_default();
                pixels.clear();
                pixels.reserve(width * h as usize);
                for i in 0..h as usize {
                    let offset = start + i * stride;
                    pixels.extend_from_slice(&self.dst[offset..offset + width]);
                }
                *panel = Some((key, pixels));
            }
        } else if !self.settings_base(win, run, active) {
            return;
        }
        self.settings_content(win, run, flags, workers);
    }

    // Returns whether the view still has content above its controls.
    fn settings_base(
        &mut self,
        win: &super::super::settings::Window,
        run: &Replay,
        active: bool,
    ) -> bool {
        let l = run.logistics().expect("game desktop");
        let s = &self.ui.desktop;
        let art = &self.ui.art;
        let w = win.area.2;
        let rect = |x, y, w, h| win.rect(x, y, w, h);
        self.frame(
            win.area,
            if matches!(win.view, View::Help(_) | View::Document(_)) {
                P::Button
            } else if matches!(
                win.view,
                View::Map
                    | View::Options
                    | View::Midi
                    | View::Cd
                    | View::Quit
                    | View::Post
                    | View::Mission
                    | View::General
                    | View::Buildings
                    | View::Inventory
                    | View::Production
                    | View::Productivity
                    | View::Trade
                    | View::Vessel
                    | View::PortName
            ) {
                P::Pattern
            } else {
                P::Green
            },
        );
        let title = rect(36, 1, w - 71, 20);

        let title_tile = if s.state(win.view, Part::Title).0 {
            P::SelectedTitle
        } else if active || win.folded {
            P::ActiveTitle
        } else {
            P::InactiveTitle
        };
        let caption = win.trade.as_ref().map_or_else(
            || art.labels[&win.title()].as_slice(),
            |editor| editor.title(art),
        );
        self.title(caption, title, title_tile);
        for (part, x, tiles) in [
            (Part::Close, 1, [P::Close, P::CloseHover, P::ClosePressed]),
            (Part::Roll, w - 17, [P::Roll, P::RollHover, P::RollPressed]),
        ] {
            let (down, over) = s.state(win.view, part);
            self.tile(
                tiles[if down { 2 } else { usize::from(over) }],
                rect(x, 1, 16, 16),
            );
        }
        if win.folded {
            return false;
        }
        if let Some(editor) = &win.trade {
            self.trade(win, editor, run);
            return false;
        }
        if self.statistics(win, run) {
            return false;
        }
        let order = (win.view == View::Transport).then(|| l.transport_order());
        let vessel = run.campaign().and_then(|c| c.ships().get(win.page));
        if win.view == View::Fleet {
            self.paper(rect(11, 21, 230, 162));
        }
        win.buttons(art, |part, r, icon, _| {
            let (down, hover) = s.state(win.view, part);
            let disabled = matches!(part, Part::Ship(_)) && vessel.is_none();
            if self.skin().is_some()
                && (!disabled || self.window_icons())
                && self.picture_button(part, r, down && !disabled, hover && !disabled)
            {
                if disabled {
                    self.tint(r, &self.gfx.panel_shade);
                }
                return;
            }
            if let Part::MapButton(control) = part {
                let red = control != minimap::Control::Zoom;
                let selected = self.skin().is_some() && s.minimap.selected(control);
                self.bevel(r, usize::from(red), down || selected, hover);
                self.clipped_sprite(&art.icons[&icon], r, r.center(), 128);
                return;
            }
            if part == Part::Ship(15) {
                self.gold_button(r, down, hover);
                if let Some(c) = run.campaign().filter(|_| vessel.is_some()) {
                    self.maritime_text(
                        &art.catalog.format(
                            "ship.cargo",
                            &[("count", c.manifest(win.page).len().to_string().as_bytes())],
                        ),
                        r,
                        if down { 3 } else { 1 },
                    );
                } else {
                    self.tint(r, &self.gfx.panel_shade);
                }
                return;
            }
            if part == Part::Ship(14) {
                self.gold_button(r, down, hover);
                self.button_label(art.tr("trade.title"), r, down);
                if run.campaign().is_none() {
                    self.tint(r, &self.gfx.panel_shade);
                }
                return;
            }
            if part == Part::CloseMission {
                self.gold_button(r, down, hover);
                self.button_label(&art.labels[&144], r, down);
                return;
            }
            if win.view == View::Post && icon == 12 {
                self.gold_button(r, down, hover);
                self.sprite(&art.sprites["iocon_012"], r.center());
                return;
            }
            if let Part::Control(action) = part {
                self.option_button(win.view, action, r, icon, down, hover);
                return;
            }
            let chosen = (self.skin().is_some() || order.is_some())
                && matches!(part, Part::Tab(i) if i == win.page);
            self.gold_button(r, (down || chosen) && !disabled, hover && !disabled);
            if self.settings_icon(win.view, part, order.as_deref(), r, down) {
                return;
            }
            if let (Some(groups), Part::Tab(i)) = (&order, part) {
                let group = groups[i];
                match group {
                    3 | 12 => {
                        self.sprite(&art.icons[&if group == 3 { 62 } else { 93 }], r.center())
                    }
                    _ => self.slot(
                        art.wares[[0, 1, 2, 0, 9, 10, 11, 12, 13, 14, 15, 20, 0, 30]
                            [usize::from(group)]],
                        r.center(),
                    ),
                }
                return;
            }
            self.sprite(&art.icons[&icon], r.center());
            if disabled {
                self.tint(r, &self.gfx.panel_shade)
            }
        });
        true
    }

    fn settings_content(
        &mut self,
        win: &super::super::settings::Window,
        run: &Replay,
        flags: &FlagSprites,
        workers: Option<&crate::assets::Workers>,
    ) {
        let l = run.logistics().expect("game desktop");
        let s = &self.ui.desktop;
        let art = &self.ui.art;

        let rect = |x, y, w, h| win.rect(x, y, w, h);
        let vessel = run.campaign().and_then(|c| c.ships().get(win.page));
        match win.view {
            View::Post => self.draw_post(win, run, flags, workers),
            View::Mission => self.mission_hint(win, run),
            View::Military => {
                for i in 0..7 {
                    self.bar(
                        rect(45, 29 + 32 * i, 76, 16),
                        l.management().military(i as u8),
                    );
                }
            }
            View::Transport => {}
            View::Fleet => {
                if let (Some(v), Some(c)) = (vessel, run.campaign()) {
                    use crate::logistics::StockItem;
                    let name = super::super::trade::label(
                        art,
                        c,
                        crate::logistics::campaign::NameTarget::Ship(win.page),
                    );
                    let panel = rect(11, 21, 230, 162);
                    let count = format!("{}/{}", win.page + 1, c.ships().len());
                    self.maritime_text(&name, panel.offset(19, 15, 151, 16), 26);
                    self.maritime_text(count.as_bytes(), panel.offset(170, 15, 42, 16), 26);
                    let mut cargo = c.manifest(win.page);
                    // Bottom-align the 16-place rows. One row fits below
                    // the centered portrait, additional rows share its space.
                    let last_row = cargo.len().saturating_sub(1) as i32 / 16;
                    self.ship_portrait(panel.offset(0, 0, panel.2, panel.3 - 14 * last_row));
                    self.register_status(win, c);
                    cargo.sort_by_key(|item| match item {
                        StockItem::Ware(m) => *m as usize,
                        StockItem::Worker(j) => {
                            31 + art
                                .jobs
                                .iter()
                                .position(|&(k, _)| k == *j as usize)
                                .unwrap()
                        }
                    });
                    for (i, item) in cargo.into_iter().enumerate() {
                        let x = panel.0 + 40 + 10 * (i as i32 % 16);
                        let y = panel.1 + 136 - 12 * (last_row - i as i32 / 16);
                        match item {
                            StockItem::Ware(m) => {
                                self.slot(2200 + self.gfx.carry[m as usize], (x, y))
                            }
                            StockItem::Worker(job) => {
                                if let Some(art) = workers {
                                    crate::render::settlement::Painter {
                                        color: c.color_slot(0),
                                        dst: self.dst,
                                        node: v.position(),
                                        cues: &mut vec![],
                                        gfx: self.gfx,
                                        flags: art.national(flags, c.cast(0)),
                                        phase: 0,
                                    }
                                    .figure(
                                        art,
                                        job,
                                        None,
                                        false,
                                        (Direction::SouthWest as usize, 0),
                                        (x + 10, y + 7),
                                    );
                                }
                            }
                        }
                    }
                } else {
                    self.draw_caption(
                        &art.labels[&533],
                        rect(11, 21, 230, 162),
                        false,
                        None,
                        Some(26),
                        None,
                    );
                }
            }
            View::Goods | View::Tools => {
                let goods = win.view == View::Goods;
                if goods {
                    self.label(
                        &art.labels[&art.tabs[win.page].1],
                        rect(15, 53, 200, 20),
                        false,
                    );
                }
                for (i, &which) in win.group().rows().iter().enumerate() {
                    let bar = win.bar(i);
                    let v = l.priorities().get(which).expect("known priority");
                    self.bar(bar, v);
                    if goods {
                        let text = &art.labels[&art.tabs[win.page].2[i]];
                        let lift = if self.skin().is_some() { 14 } else { 10 };
                        // The reading line ends at the bar's top border.
                        let height = if self.skin().is_some() && self.reading_font().is_some() {
                            lift
                        } else {
                            bar.3
                        };
                        self.label(text, Rect(bar.0, bar.1 - lift, bar.2, height), true);
                    }
                }
            }
            View::Help(tools) => {
                for (row, line) in art.help[tools].iter().enumerate() {
                    for (i, c) in line.chunks(1).enumerate() {
                        self.label(
                            c,
                            rect(11 + i as i32 * 8, 20 + row as i32 * 14, 8, 12),
                            false,
                        );
                    }
                }
            }
            View::Options => {
                let crest = rect(12, 23, 222, 16);
                if self.window_icons() {
                    self.illustration(crate::assets::visual::hud::Role::Soldier, crest);
                } else {
                    self.sprite(&art.icons[&12], crest.center());
                }
                self.draw_caption(
                    &art.labels[&3],
                    rect(12, 39, 222, 16),
                    false,
                    None,
                    Some(98),
                    None,
                );
                self.label(art.tr("settings.language"), rect(17, 57, 106, 23), false);
                self.label(
                    art.tr("settings.interface_scale"),
                    rect(14, 82, 130, 23),
                    false,
                );
                for (y, width, id) in [
                    (108, 162, 182),
                    (148, 162, 251),
                    (192, 134, 129),
                    (232, 134, 128),
                ] {
                    self.label(&art.labels[&id], rect(55, y, width, 36), false);
                }
                for (y, id, value) in [
                    (330, 223, s.audio.music_volume),
                    (352, 221, s.audio.fx_volume),
                ] {
                    self.label(&art.labels[&id], rect(17, y, 120, 20), false);
                    self.bar(rect(157, y, 50, 20), (u16::from(value) * 100 / 127) as u8);
                }
            }
            View::Document(index) => {
                for (row, line) in art.documents[index]
                    .iter()
                    .skip(win.page)
                    .take(ROWS)
                    .enumerate()
                {
                    // TEXTOUT::Put centers glyphs on an 8-pixel pitch,
                    // clipping at the list boundary, not the cell.
                    let list = rect(11, 20, 418, 368);
                    for (i, &c) in line.iter().enumerate() {
                        let Some(Some((w, glyph))) = art.font.get(c.wrapping_sub(32) as usize)
                        else {
                            continue;
                        };
                        let x = list.0 + 8 * i as i32 + (8 - w) / 2;
                        self.clipped_sprite(glyph, list, (x, list.1 + 11 * row as i32 + 1), 1);
                    }
                }
            }
            View::Cd => self.label(&art.labels[&315], rect(31, 27, 160, 20), false),
            View::General
            | View::Production
            | View::Buildings
            | View::Inventory
            | View::Productivity => unreachable!(),
            View::Map
            | View::Main
            | View::Midi
            | View::Quit
            | View::Trade
            | View::Vessel
            | View::PortName => {}
        }
        let tip = match win.view {
            View::Tools => Some(rect(11, 364, 144, 16)),
            View::Main => Some(rect(12, 166, 166, 12)),
            _ => None,
        };
        if let Some(r) = tip {
            self.tip_line(r, run, false);
        }
    }

    fn option_button(
        &mut self,
        view: View,
        action: Control,
        r: Rect,
        icon: u8,
        down: bool,
        hover: bool,
    ) {
        use Control::*;
        let art = &self.ui.art;
        let look = match action {
            Open(View::Quit) | Cancel => 1,
            Track(0) | Confirm => 3,
            Scroll(_) => 4,
            _ => 0,
        };
        let chosen =
            self.skin().is_some() && matches!(action,Track(i) if i==self.ui.desktop.audio.track);
        self.bevel(r, look, down || chosen, hover);
        if self.settings_icon(view, Part::Control(action), None, r, down) {
            return;
        }
        let id = match action {
            Language => return self.button_label(art.language.name(), r, down),
            Scale => return self.button_label(self.ui.ui_scale().label(art), r, down),
            Open(View::Quit) => 125,
            Open(View::Midi) => 188,
            Open(View::Cd) => 181,
            Track(0) => 314,
            Track(n) => {
                self.button_label(n.to_string().as_bytes(), r, down);
                return;
            }
            _ => {
                let icon = match action {
                    Music if self.ui.desktop.audio.track == 0 => 99,
                    Effects if !self.ui.desktop.audio.effects => 97,
                    _ => icon,
                };
                self.sprite(&art.icons[&icon], r.center());
                return;
            }
        };
        self.button_label(&art.labels[&id], r, down);
    }

    pub(super) fn gold_button(&mut self, r: Rect, down: bool, hover: bool) {
        self.bevel(r, 0, down, hover);
    }
    pub(super) fn bevel(&mut self, r: Rect, look: usize, down: bool, hover: bool) {
        if self.skin().is_some() {
            self.face(r, down || look == 2, hover);
            return;
        }
        let Rect(x, y, w, h) = r;
        self.black(r);
        let edges = if down {
            [
                Rect(x + w - 2, y + 2, 2, h - 2),
                Rect(x + w - 1, y + 1, 1, 1),
                Rect(x + 2, y + h - 2, w - 4, 2),
                Rect(x + 1, y + h - 1, 1, 1),
            ]
        } else {
            [
                Rect(x, y, w - 2, 2),
                Rect(x + w - 2, y, 1, 1),
                Rect(x, y + 2, 2, h - 4),
                Rect(x, y + h - 2, 1, 1),
            ]
        };
        // BUTTON::Draw uses solid palette indices for LOOK_PLAIN.
        if look == 4 {
            let mut fill = |Rect(x, y, w, h): Rect, color: u8| {
                for row in y..y + h {
                    let start = row as usize * self.dst.stride() + x as usize;
                    self.dst[start..start + w as usize].fill(color);
                }
            };
            for edge in edges {
                fill(edge, 232);
            }
            fill(
                Rect(x + 2, y + 2, w - 4, h - 4),
                if hover { 230 } else { 228 },
            );
            return;
        }
        for edge in edges {
            self.tile(
                [P::ButtonEdge, P::RedEdge, P::GreenEdge, P::LightEdge][look],
                edge,
            );
        }
        self.tile(
            [
                [P::Button, P::ButtonHover],
                [P::Red, P::RedHover],
                [P::Green, P::GreenHover],
                [P::Light, P::LightHover],
            ][look][usize::from(hover)],
            Rect(x + 2, y + 2, w - 4, h - 4),
        );
    }
    pub(super) fn productivity_bar(&mut self, r: Rect, value: u8) {
        self.bar(r, value);
        let text = format!("{value}%");
        // The reading face centers actual ink in the gauge. SLIDER's
        // bitmap baseline uses CANVAS::Center one logical pixel lower.
        if !self.reading_number(text.as_bytes(), r, skin::IVORY) {
            self.label(text.as_bytes(), r.offset(0, 1, r.2, r.3), true);
        }
    }

    pub(super) fn bar(&mut self, r: Rect, v: u8) {
        let (width, color) = bar_fill(r.2, v);
        if self.skin().is_some() {
            self.fill(r, 0xff01091a);
            self.outline(r, 0xff9b703a);
            let bar = r.offset(3, 3, width as i32, r.3 - 6);
            self.fill(
                bar,
                match color {
                    137 => 0xffad4142,
                    5 => 0xffbf781d,
                    _ => 0xff267567,
                },
            );
            self.fill(bar.offset(0, 0, bar.2, 1), 0x80fff3bc);
            return;
        }
        self.gold_button(r, true, true);
        for y in r.1 + 3..r.1 + r.3 - 3 {
            let start = y as usize * self.dst.stride() + (r.0 + 3) as usize;
            self.dst[start..start + width].fill(color);
        }
    }
    pub(super) fn label(&mut self, text: &[u8], r: Rect, small: bool) {
        self.caption(text, r, small, None);
    }
    // A CANVAS print uses a baseline origin and a supplied foreground ramp.
    // The caller chooses a semantic role. Width never selects a different face.
    pub(super) fn caption(
        &mut self,
        text: &[u8],
        r: Rect,
        small: bool,
        print: Option<(i32, i32, u8)>,
    ) {
        self.draw_caption(text, r, small, print, None, None);
    }

    // STRBUTTON / TEXTBUTTON keep FONT_NORMAL even when the title overflows.
    pub(super) fn button_label(&mut self, text: &[u8], r: Rect, down: bool) {
        let font = &self.ui.art.font;
        let color = Some(if down { 3 } else { 1 });
        // The DOS save-slot press changes the ramp and bevel, not the baseline.
        if r.3 >= 28 && text_width(font, text) > r.2 - 4 {
            if let Some((_, i)) = text
                .iter()
                .enumerate()
                .filter(|(_, b)| **b == b' ')
                .map(|(i, _)| {
                    (
                        text_width(font, &text[..i]).max(text_width(font, &text[i + 1..])),
                        i,
                    )
                })
                .min()
            {
                let half = r.3 / 2;
                for (y, line) in [(0, &text[..i]), (half, &text[i + 1..])] {
                    self.draw_caption(line, r.offset(0, y, r.2, half), false, None, color, None);
                }
                return;
            }
        }
        self.draw_caption(text, r, false, None, color, None);
    }

    pub(super) fn draw_caption(
        &mut self,
        text: &[u8],
        r: Rect,
        small: bool,
        print: Option<(i32, i32, u8)>,
        fixed: Option<u8>,
        heading: Option<&crate::assets::Glyphs>,
    ) {
        // Explicit CANVAS coordinates and character cells keep their own metrics.
        if print.is_none() && r.2 > 8 {
            let px = if heading.is_some() {
                15
            } else if small {
                11
            } else {
                12
            };
            let ink = match fixed.unwrap_or(1) {
                3 | 19 | 26 => skin::INK,
                98 => 0xffc7cddd,
                136 | 137 => 0xffff9489,
                45 => 0xff8ff1bc,
                _ => skin::IVORY,
            };
            if self.reading(text, r, px, ink) {
                return;
            }
        }
        self.bitmap_caption(text, r, small, print, fixed, heading);
    }

    pub(super) fn bitmap_caption(
        &mut self,
        text: &[u8],
        r: Rect,
        small: bool,
        print: Option<(i32, i32, u8)>,
        fixed: Option<u8>,
        heading: Option<&crate::assets::Glyphs>,
    ) {
        let art = &self.ui.art;
        let font = heading.unwrap_or(if small { &art.numbers } else { &art.font });
        let glyphs = text.iter().filter_map(|&c| glyph(font, c));
        let width = text_width(font, text);
        // A final one-pixel tightening for short fixed Gold controls.
        let gaps = text.len().saturating_sub(1) as i32;
        let tighten = if print.is_none() && !small {
            (width - r.2 + 2).clamp(0, gaps)
        } else {
            0
        };
        let width = width - tighten;
        let (mut x, y, color) = if let Some((right, y, c)) = print {
            (right - width, y, c)
        } else {
            (
                r.0 + (r.2 - width) / 2,
                r.1 + (r.3
                    - if heading.is_some() {
                        14
                    } else if small {
                        9
                    } else {
                        11
                    })
                    / 2
                    + 1,
                fixed.unwrap_or(1),
            )
        };
        for (i, (advance, glyph)) in glyphs.enumerate() {
            self.clipped(glyph, r, (x, y), color, self.skin().is_some());
            x += advance;
            if gaps > 0 {
                x -= ((i as i32 + 1) * tighten / gaps) - (i as i32 * tighten / gaps);
            }
        }
    }
    // A ramp base of 128 preserves the sprite's original palette.
    pub(super) fn clipped_sprite(&mut self, shape: &Shape, r: Rect, p: Point, color: u8) {
        self.clipped(shape, r, p, color, false);
    }
    fn clipped(&mut self, shape: &Shape, r: Rect, (x, y): Point, color: u8, lettering: bool) {
        let id = self.dst.shape_id(shape);
        for span in &shape.spans {
            let row = y + span.y;
            for (i, &pixel) in span.pixels.iter().enumerate() {
                let col = x + span.x + i as i32;
                if r.contains((col, row)) && self.dst.size.contains((col, row)) {
                    let offset = row as usize * self.dst.stride() + col as usize;
                    // The dense data faces retain their original glyph
                    // widths. Select the ink before clearing the RGBA face.
                    let ink = if lettering && (128..=130).contains(&pixel) {
                        let [_, red, green, blue] = self.dst.ink[offset].to_be_bytes();
                        if red > 145 && green > 68 && blue < 100 {
                            Some(skin::INK)
                        } else {
                            match color {
                                1 | 3 => Some(skin::IVORY),
                                26 => Some(skin::INK),
                                136 => Some(0xffff9489),
                                _ => None,
                            }
                        }
                    } else {
                        None
                    };
                    self.dst.cover(offset, 1);
                    if let Some(rgb) = ink {
                        self.dst.ink[offset] = rgb;
                    }
                    self.dst[offset] = if (128..=130).contains(&pixel) {
                        color + (pixel - 128)
                    } else {
                        pixel
                    };
                    if id != 0 {
                        self.dst.tag(id, offset, 1, false);
                    }
                }
            }
        }
    }
}

fn glyph(font: &crate::assets::Glyphs, c: u8) -> Option<&(i32, Shape)> {
    let i = c.checked_sub(32)? as usize;
    font.get(i)?
        .as_ref()
        .or_else(|| font[(b'?' - 32) as usize].as_ref())
}

pub(super) fn text_width(font: &crate::assets::Glyphs, text: &[u8]) -> i32 {
    text.iter()
        .filter_map(|&c| glyph(font, c))
        .map(|g| g.0)
        .sum()
}

pub(super) fn productivity_color(value: u8) -> u8 {
    match value {
        0..=14 => 137,
        15..=49 => 5,
        _ => 45,
    }
}

fn bar_fill(width: i32, value: u8) -> (usize, u8) {
    let color = productivity_color(value);
    (((width - 6) * i32::from(value) / 100) as usize, color)
}

#[test]
fn plain_bar_uses_integer_truncation_and_palette_thresholds() {
    assert_eq!(bar_fill(120, 0), (0, 137));
    assert_eq!(bar_fill(120, 14), (15, 137));
    assert_eq!(bar_fill(120, 15), (17, 5));
    assert_eq!(bar_fill(120, 49), (55, 5));
    assert_eq!(bar_fill(120, 50), (57, 45));
    assert_eq!(bar_fill(80, 100), (74, 45));
}
