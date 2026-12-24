//! Gold priority windows use the original indexed surface, including fonts.
//! The control rectangles are also used by the mouse dispatcher.
use super::*;

impl Desk<'_> {
    pub(super) fn settings(&mut self, l: &Logistics) {
        let s = &self.ui.settings;
        let art = &self.ui.art;
        for (z, win) in s.stack.iter().enumerate() {
            let w = win.area.2;
            let rect = |x, y, w, h| win.rect(x, y, w, h);
            self.frame(
                win.area,
                if matches!(win.view, View::Help(_)) {
                    "back_01"
                } else {
                    "back_05"
                },
            );
            let title = rect(36, 1, w - 71, 20);
            let active = z + 1 == s.stack.len();
            let title_tile = if s.state(win.view, Part::Title).0 {
                "titleslc"
            } else if active || win.folded {
                "titleact"
            } else {
                "titlepas"
            };
            self.tile(title_tile, title);
            self.label(&art.labels[&win.title()], title, false);
            for (part, x, tiles) in [
                (Part::Close, 1, ["closicup", "closicsl", "closicdn"]),
                (Part::Roll, w - 17, ["iconicup", "iconicsl", "iconicdn"]),
            ] {
                let (down, over) = s.state(win.view, part);
                self.tile(
                    tiles[if down { 2 } else { usize::from(over) }],
                    rect(x, 1, 16, 16),
                );
            }
            if win.folded {
                continue;
            }
            win.buttons(art, |part, r, icon, _| {
                let (down, hover) = s.state(win.view, part);
                self.gold_button(r, down, hover);
                self.sprite(&art.icons[&icon], r.center());
            });
            match win.view {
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
                            self.label(text, Rect(bar.0, bar.1 - 10, bar.2, bar.3), true);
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
                View::Main => {}
            }
            let tip = match win.view {
                View::Tools => Some(rect(11, 364, 144, 16)),
                View::Main => Some(rect(12, 166, 166, 12)),
                _ => None,
            };
            if let (Some(r), Some(id)) = (tip, s.tip) {
                for y in r.1..r.1 + r.3 {
                    let start = y as usize * WIDTH + r.0 as usize;
                    for p in &mut self.dst[start..start + r.2 as usize] {
                        *p = self.gfx.panel_shade[*p as usize];
                    }
                }
                self.label(&art.labels[&id], r, false);
            }
        }
    }

    fn gold_button(&mut self, r: Rect, down: bool, hover: bool) {
        self.bevel(r, 0, down, hover);
    }
    pub(super) fn bevel(&mut self, r: Rect, look: usize, down: bool, hover: bool) {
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
        for edge in edges {
            self.tile(["rahm_00", "rahm_01", "rahm_02", "rahm_03"][look], edge);
        }
        self.tile(
            [
                ["back_01", "back_00"],
                ["back_03", "back_02"],
                ["back_05", "back_04"],
                ["back_07", "back_06"],
            ][look][usize::from(hover)],
            Rect(x + 2, y + 2, w - 4, h - 4),
        );
    }
    pub(super) fn bar(&mut self, r: Rect, v: u8) {
        self.gold_button(r, true, true);
        let (width, color) = bar_fill(r.2, v);
        for y in r.1 + 3..r.1 + r.3 - 3 {
            let start = y as usize * WIDTH + (r.0 + 3) as usize;
            self.dst[start..start + width].fill(color);
        }
    }
    pub(super) fn label(&mut self, text: &[u8], r: Rect, small: bool) {
        self.caption(text, r, small, None);
    }
    // A CANVAS print uses a baseline origin and a supplied foreground ramp.
    // Other text is centered in its control, with the original small-font fit.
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
        self.draw_caption(text, r, false, None, Some(if down { 3 } else { 1 }), None);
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
        let art = &self.ui.art;
        let font = heading.unwrap_or(if small { &art.numbers } else { &art.font });
        let glyphs = text
            .iter()
            .filter_map(|&c| font.get(c.checked_sub(32)? as usize)?.as_ref());
        let width = text
            .iter()
            .filter(|&&c| (32..=191).contains(&c))
            .filter_map(|&c| font[(c - 32) as usize].as_ref())
            .map(|g| g.0)
            .sum::<i32>();
        if print.is_none()
            && fixed.is_none()
            && heading.is_none()
            && width > r.2
            && !small
            && text.len() > 1
        {
            return self.label(text, r, true);
        }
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
        for (advance, glyph) in glyphs {
            for span in &glyph.spans {
                let row = y + span.y;
                for (i, &pixel) in span.pixels.iter().enumerate() {
                    let col = x + span.x + i as i32;
                    if r.contains((col, row)) {
                        self.dst[row as usize * WIDTH + col as usize] =
                            if (128..=130).contains(&pixel) {
                                color + (pixel - 128)
                            } else {
                                pixel
                            };
                    }
                }
            }
            x += advance;
        }
    }
}

fn bar_fill(width: i32, value: u8) -> (usize, u8) {
    let color = match value {
        0..=14 => 137,
        15..=49 => 5,
        _ => 45,
    };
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
