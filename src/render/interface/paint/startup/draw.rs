use super::*;

fn backdrop(canvas: &mut [u8], picture: &Picture) {
    canvas.copy_from_slice(&picture.pixels);
}

fn present(frame: &mut [u32], canvas: &[u8], picture: &Picture) {
    for (dst, &c) in frame.iter_mut().zip(canvas) {
        *dst = picture.palette[c as usize];
    }
}

impl Startup {
    pub fn loading(
        &mut self,
        root: &Path,
        set: u8,
        mission: Option<(bool, u8)>,
        phase: usize,
        title: &[u8],
    ) -> io::Result<&[u32]> {
        let picture = Picture::loading(root, set, mission, phase)?;
        backdrop(&mut self.canvas, &picture);
        // DrawBanner halves the measured width before subtracting. A
        // 641-wide centering box keeps that rounding for odd widths.
        let mut d = Desk {
            dst: &mut self.canvas,
            gfx: &self.gfx,
            ui: &self.ui,
        };
        d.draw_caption(
            title,
            Rect(0, 429, 641, 14),
            false,
            None,
            None,
            Some(&self.ui.art.large),
        );
        present(&mut self.frame, &self.canvas, &picture);
        Ok(&self.frame)
    }

    pub fn draw(&mut self) -> &[u32] {
        self.draw_page(true)
    }

    pub(super) fn draw_page(&mut self, pointer: bool) -> &[u32] {
        use StartScreen::*;
        let page = match self.page {
            Title => 997,
            Main | Roman | Chapters | Campaigns | Missions(_) => 10,
            Free | Maps => 15,
            Options | Resolution => 13,
            World => 990,
            Victory { world: true, .. } => {
                if self.world_completed == 511 {
                    666
                } else {
                    667
                }
            }
            Victory {
                world: false,
                chapter: 10,
            } => 895,
            Victory { .. } => 896,
        };
        let picture = &self.pages[&page];
        let buttons = self.buttons();
        backdrop(&mut self.canvas, picture);
        let art = &self.ui.art;
        let text = |id| art.labels[&id].as_slice();
        let mut d = Desk {
            dst: &mut self.canvas,
            gfx: &self.gfx,
            ui: &self.ui,
        };
        let heading = |d: &mut Desk, id, y| {
            d.draw_caption(
                text(id),
                Rect(70, y, 500, 20),
                false,
                None,
                None,
                Some(&self.ui.art.large),
            )
        };
        match self.page {
            Title => {}
            Main => {
                d.label(text(355), Rect(0, 460, 270, 20), false);
                if art.original == crate::assets::Language::De {
                    let date = String::from_utf8_lossy(text(356))
                        .replacen("%s", "Aug 11 1997", 1)
                        .replacen("%s", "15:21:40", 1);
                    d.label(date.as_bytes(), Rect(420, 460, 220, 20), false);
                } else {
                    // PAGE_MAIN uses the translated large title on the English release.
                    d.draw_caption(
                        text(340),
                        Rect(0, 16, 320, 100),
                        false,
                        None,
                        None,
                        Some(&art.large),
                    );
                }
            }
            Roman => {
                heading(&mut d, 394, 40);
                d.label(
                    text(399 + usize::from(self.roman)),
                    Rect(170, 130, 300, 20),
                    false,
                );
            }
            Campaigns => d.draw_caption(
                art.tr("startup.campaigns"),
                Rect(70, 40, 500, 20),
                false,
                None,
                None,
                Some(&art.large),
            ),
            Missions(i) => {
                let title = &self.native[i].title;
                // Keep longer titles clear of the logo on SETUP010.
                let width = (settings::text_width(&art.large, title) + 2).min(440);
                let area = Rect((320 - width / 2).max(195), 40, width, 20);
                d.campaign_caption(title, area, false, true);
            }
            Chapters => heading(&mut d, 398, 40),
            World => {
                for i in 0..self.atlas.pixels.len() {
                    let color = self.atlas.pixel(i, self.unlocked[1]);
                    if color != 0 {
                        d.dst[(30 + i / 512) * 640 + 64 + i % 512] = color;
                    }
                }
                for (i, area) in self.atlas.regions.iter().enumerate() {
                    if self.world_completed & (1 << i) != 0 {
                        d.sprite(&art.sprites["iobob_04"], area.completed)
                    }
                }
                d.sprite(
                    &art.sprites["iobob_03"],
                    self.atlas.regions[usize::from(self.world) - 1].selected,
                );
            }
            Free => {
                heading(&mut d, 348, 20);
                let count = self.maps[self.chosen.0]
                    .get(self.chosen.1)
                    .map_or(0, |m| m.players);
                d.players(count, &self.free);
            }
            Maps => d.picker(&self.picker, &self.maps[self.picker.group]),
            Options => {
                heading(&mut d, 390, 20);
                let area = Rect(170, 120, 300, 20);
                if self.resolution < 3 {
                    d.label(text(212 + self.resolution), area, false);
                } else {
                    let (w, h) = crate::render::Resolution::ALL[self.resolution].size();
                    d.label(format!("{w} x {h}").as_bytes(), area, false);
                }
                d.label(text(583), Rect(70, 260, 500, 20), false);
                d.label(b"X11", Rect(170, 285, 300, 20), false);
            }
            Resolution => heading(&mut d, 391, 20),
            Victory {
                world: false,
                chapter: 10,
            } => {}
            Victory { world, chapter } => {
                let line = if world {
                    text(if self.world_completed == 511 {
                        582
                    } else {
                        581
                    })
                    .to_vec()
                } else {
                    String::from_utf8_lossy(text(422))
                        .replace("%d", &chapter.to_string())
                        .into_bytes()
                };
                d.draw_caption(
                    &line,
                    Rect(40, 420, 560, 40),
                    false,
                    None,
                    None,
                    Some(&self.ui.art.large),
                );
            }
        }
        for Button {
            rect,
            label,
            look,
            action,
        } in buttons
        {
            let enabled = action != Action::Disabled;
            let hover = enabled
                && self.ui.files.is_none()
                && self.keyboard.map_or_else(
                    || self.ui.mouse.is_some_and(|p| rect.contains(p)),
                    |focus| focus == action,
                );
            let down = hover && self.pressed == Some(action);
            if let Action::Participate(i) = action {
                let icon = if self.free.active & (1 << i) != 0 {
                    14
                } else {
                    22
                };
                d.bevel(rect, look, down, hover);
                let (x, y) = rect.center();
                let shift = i32::from(down);
                d.sprite(&art.icons[&icon], (x + shift, y + shift));
                continue;
            }
            let title;
            let name = if self.page == Main && action == Action::Go(Campaigns) {
                art.tr("startup.campaigns")
            } else if let Action::Shift(delta) = action {
                if delta < 0 {
                    &b"<"[..]
                } else {
                    &b">"[..]
                }
            } else if self.page == Campaigns && matches!(action, Action::Pick(_)) {
                if let Some(&(_, key)) = BUILTINS.get(label) {
                    art.tr(key)
                } else {
                    &self.native[label - BUILTINS.len()].title
                }
            } else if let Missions(i) = self.page {
                if matches!(action, Action::Pick(_) | Action::Disabled) {
                    &self.native[i].missions[label].label
                } else {
                    text(label)
                }
            } else if matches!(
                action,
                Action::Scale | Action::Language | Action::VisualStyle
            ) {
                let (label, value) = if action == Action::Language {
                    ("settings.language", art.language.name())
                } else if action == Action::VisualStyle {
                    let style: &[u8] = match self.profile {
                        crate::assets::VisualProfile::Gold => b"Original",
                        crate::assets::VisualProfile::Cozy => b"Cozy",
                    };
                    ("settings.visual_style", style)
                } else {
                    ("settings.interface_scale", self.scale.label(art))
                };
                title = [art.tr(label), b"  ", value].concat();
                &title
            } else if label == 0 {
                title = self.maps[self.chosen.0]
                    .get(self.chosen.1)
                    .map_or_else(|| b"-".to_vec(), |m| [&b"'"[..], &m.title, b"'"].concat());
                &title
            } else {
                text(label)
            };
            d.bevel(rect, look, down, hover);
            if matches!(self.page, Campaigns | Missions(_))
                && matches!(action, Action::Pick(_) | Action::Disabled)
            {
                d.campaign_caption(name, rect, down, false);
            } else {
                d.button_label(name, rect, down);
            }
            if !enabled {
                d.tint(rect, &picture.disabled);
            }
        }
        if let Some(dialog) = self.ui.files.as_ref() {
            d.files(dialog)
        }
        if let Some(message) = self.message {
            d.label(art.tr(message), Rect(190, 0, 260, 20), false)
        }
        if let Some(p) = self.ui.mouse.filter(|_| pointer) {
            d.sprite(
                &art.theme
                    .image(if self.ui.left { O::Pressed } else { O::Pointer })
                    .shape,
                p,
            );
        }
        present(&mut self.frame, &self.canvas, picture);
        &self.frame
    }
}

impl Desk<'_> {
    // A forty-character title plus a numeral can exceed even the bitmap
    // renderer's one-pixel tightening. Only then fit the same indexed
    // lettering horizontally, keeping the bevel and baseline untouched.
    fn campaign_caption(&mut self, text: &[u8], rect: Rect, down: bool, heading: bool) {
        let font = if heading {
            &self.ui.art.large
        } else {
            &self.ui.art.font
        };
        let draw = |d: &mut Desk, area| {
            if heading {
                d.draw_caption(text, area, false, None, None, Some(font));
            } else {
                d.button_label(text, area, down);
            }
        };
        let width = settings::text_width(font, text) + 2;
        if width <= rect.2 + text.len().saturating_sub(1) as i32 {
            draw(self, rect);
            return;
        }
        let size = Resolution {
            w: width,
            h: rect.3,
        };
        let mut strip = Surface::new(size, 0);
        draw(
            &mut Desk {
                dst: &mut strip,
                gfx: self.gfx,
                ui: self.ui,
            },
            Rect(0, 0, width, rect.3),
        );
        let stride = self.dst.stride();
        for (dy, row) in strip.chunks_exact(width as usize).enumerate() {
            let start = (rect.1 as usize + dy) * stride + rect.0 as usize + 2;
            for (x, &ink) in row.iter().enumerate() {
                if ink != 0 {
                    self.dst[start + x * (rect.2 - 4) as usize / width as usize] = ink;
                }
            }
        }
    }

    fn players(&mut self, count: u8, config: &FreeConfig) {
        let art = &self.ui.art;
        let text = |id| art.labels[&id].as_slice();
        for (id, x, w) in [(350, 100, 150), (351, 230, 130), (352, 440, 100)] {
            self.label(text(id), Rect(x, 70, w, 20), false);
        }
        for i in 0..count {
            let y = 90 + 30 * i32::from(i);
            for row in y..y + 20 {
                let pos = row as usize * 640 + 30;
                self.dst[pos..pos + 20].fill(129 + 4 * i);
            }
            let name = String::from_utf8_lossy(text(349)).replace("%ld", &(i + 1).to_string());
            self.label(name.as_bytes(), Rect(50, y, 100, 20), false);
            if config.active & (1 << i) != 0 {
                let face = &art.portraits[config.leaders[i as usize] as usize];
                self.sprite(face, (393 + 10 * i32::from(i & 1), y + 9));
                if i >= 2 {
                    self.label(text(65536 + 172), Rect(440, y, 100, 20), false);
                }
            }
        }
        for (i, id) in [357, 429, 384, 425, 423, 424].into_iter().enumerate() {
            self.label(
                text(id),
                Rect(
                    40 + 190 * (i as i32 / 2),
                    320 + 40 * (i as i32 % 2),
                    170,
                    20,
                ),
                false,
            );
        }
    }

    fn picker(&mut self, picker: &Picker, entries: &[maps::Entry]) {
        let text = |id| self.ui.art.labels[&id].as_slice();
        self.frame(Rect(214, 101, 213, 278), P::Pattern);
        self.tile(P::Corner, Rect(215, 102, 16, 16));
        self.label(text(359), Rect(250, 102, 142, 20), false);
        self.black(Rect(230, 126, 74, 172));
        for (i, m) in entries.iter().skip(picker.top).take(15).enumerate() {
            let y = 128 + i as i32 * 11;
            let color = if i + picker.top == picker.row { 1 } else { 3 };
            // LISTBOX sets TEXTOUT::cell to eight even for narrow glyphs.
            for (col, &c) in m.name.iter().take(9).enumerate() {
                if let Some((width, _)) = c
                    .checked_sub(32)
                    .and_then(|i| self.ui.art.font.get(i as usize))
                    .and_then(Option::as_ref)
                {
                    let x = 232 + col as i32 * 8 + (8 - width) / 2;
                    self.caption(
                        &[c],
                        Rect(230, y, 74, 11),
                        false,
                        Some((x + width, y, color)),
                    );
                }
            }
        }
        self.black(Rect(308, 126, 16, 172));
        let offset = (132 * picker.top)
            .checked_div(entries.len().saturating_sub(12))
            .unwrap_or(0);
        let thumb = Rect(308, 142 + offset as i32, 16, 8);
        self.bevel(thumb, 0, self.mouse_down_on(thumb), false);
        for y in [126, 282] {
            let r = Rect(308, y, 16, 16);
            self.bevel(r, 0, self.mouse_down_on(r), false);
        }
        let Some(m) = entries.get(picker.row) else {
            return;
        };
        let size = format!(":{} ", m.width);
        let height = format!(":{}", m.height);
        let players = format!(": {}", m.players);
        let lines = [
            [&b"'"[..], &m.title, b"'"].concat(),
            [text(578), b": ", &m.author].concat(),
            [text(579), size.as_bytes(), text(580), height.as_bytes()].concat(),
            [
                text(349).split(|&c| c == b' ').next().unwrap(),
                players.as_bytes(),
            ]
            .concat(),
        ];
        for (i, line) in lines.iter().enumerate() {
            self.label(line, Rect(230, 298 + 15 * i as i32, 190, 20), false);
        }
    }
}
